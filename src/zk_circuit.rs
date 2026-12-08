use halo2_proofs::poly::commitment::ParamsProver;
use halo2_proofs::poly::VerificationStrategy;
use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    plonk::{
        create_proof, keygen_pk, keygen_vk, verify_proof, Advice, Circuit, Column,
        ConstraintSystem, Error, Expression, Instance, Selector,
    },
    poly::{
        ipa::{
            commitment::{IPACommitmentScheme, ParamsIPA},
            multiopen::{ProverIPA, VerifierIPA},
            strategy::SingleStrategy,
        },
        Rotation,
    },
    transcript::{
        Blake2bRead, Blake2bWrite, Challenge255, TranscriptReadBuffer, TranscriptWriterBuffer,
    },
};
use pasta_curves::{EqAffine, Fp};
use rand::rngs::OsRng;

pub const TILE_LEN: usize = 256;

#[derive(Debug, Clone)]
pub struct CmosLivenessConfig {
    pub raw_col: Column<Advice>,
    pub mask_col: Column<Advice>,
    pub delta_col: Column<Advice>,
    pub out_col: Column<Advice>,
    pub pub_col: Column<Instance>,
    pub s_gate: Selector,
}

#[derive(Default, Clone)]
pub struct CmosLivenessCircuit {
    pub raw: Vec<Value<Fp>>,
    pub mask: Vec<Value<Fp>>,
    pub delta: Vec<Value<Fp>>,
}

impl Circuit<Fp> for CmosLivenessCircuit {
    type Config = CmosLivenessConfig;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self {
            raw: vec![Value::unknown(); TILE_LEN],
            mask: vec![Value::unknown(); TILE_LEN],
            delta: vec![Value::unknown(); TILE_LEN],
        }
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> Self::Config {
        let raw_col = meta.advice_column();
        let mask_col = meta.advice_column();
        let delta_col = meta.advice_column();
        let out_col = meta.advice_column();
        let pub_col = meta.instance_column();
        let s_gate = meta.selector();

        meta.enable_equality(out_col);
        meta.enable_equality(pub_col);

        meta.create_gate("zk_cmos_laplacian_liveness", |meta| {
            let s = meta.query_selector(s_gate);
            let r_prev = meta.query_advice(raw_col, Rotation::prev());
            let r_cur = meta.query_advice(raw_col, Rotation::cur());
            let r_next = meta.query_advice(raw_col, Rotation::next());
            let m = meta.query_advice(mask_col, Rotation::cur());
            let d = meta.query_advice(delta_col, Rotation::cur());
            let o = meta.query_advice(out_col, Rotation::cur());

            let one = Expression::Constant(Fp::from(1));
            let two = Expression::Constant(Fp::from(2));

            let binary_mask = m.clone() * (one - m.clone());
            let redaction_eq = o - (r_cur.clone() * m);
            let laplacian_eq = d - (two * r_cur - r_prev - r_next);

            vec![
                s.clone() * binary_mask,
                s.clone() * redaction_eq,
                s * laplacian_eq,
            ]
        });

        CmosLivenessConfig {
            raw_col,
            mask_col,
            delta_col,
            out_col,
            pub_col,
            s_gate,
        }
    }

    fn synthesize(&self, cfg: Self::Config, mut layouter: impl Layouter<Fp>) -> Result<(), Error> {
        let cells = layouter.assign_region(
            || "cmos_sensor_tile",
            |mut reg| {
                let mut out = Vec::with_capacity(TILE_LEN);
                for i in 0..TILE_LEN {
                    if i > 0 && i < TILE_LEN - 1 {
                        cfg.s_gate.enable(&mut reg, i)?;
                    }
                    reg.assign_advice(|| "r", cfg.raw_col, i, || self.raw[i])?;
                    reg.assign_advice(|| "m", cfg.mask_col, i, || self.mask[i])?;
                    reg.assign_advice(|| "d", cfg.delta_col, i, || self.delta[i])?;
                    let c = reg.assign_advice(|| "o", cfg.out_col, i, || self.raw[i] * self.mask[i])?;
                    out.push(c);
                }
                Ok(out)
            },
        )?;
        for (i, c) in cells.into_iter().enumerate() {
            layouter.constrain_instance(c.cell(), cfg.pub_col, i)?;
        }
        Ok(())
    }
}

pub fn prove_cmos_liveness_and_redaction(
    raw_tile: &[u8; TILE_LEN],
    mask_tile: &[u8; TILE_LEN],
) -> Result<(Vec<u8>, u128, u128), String> {
    let params: ParamsIPA<EqAffine> = ParamsIPA::new(9);
    let empty = CmosLivenessCircuit {
        raw: vec![Value::unknown(); TILE_LEN],
        mask: vec![Value::unknown(); TILE_LEN],
        delta: vec![Value::unknown(); TILE_LEN],
    };
    let vk = keygen_vk(&params, &empty).map_err(|e| format!("{:?}", e))?;
    let pk = keygen_pk(&params, vk.clone(), &empty).map_err(|e| format!("{:?}", e))?;

    let mut raw = Vec::with_capacity(TILE_LEN);
    let mut mask = Vec::with_capacity(TILE_LEN);
    let mut delta = Vec::with_capacity(TILE_LEN);
    let mut pub_out = Vec::with_capacity(TILE_LEN);

    for i in 0..TILE_LEN {
        let r_cur = Fp::from(raw_tile[i] as u64);
        let r_prev = if i > 0 { Fp::from(raw_tile[i - 1] as u64) } else { r_cur };
        let r_next = if i + 1 < TILE_LEN { Fp::from(raw_tile[i + 1] as u64) } else { r_cur };
        let m = Fp::from(mask_tile[i] as u64);
        let d = Fp::from(2) * r_cur - r_prev - r_next;

        raw.push(Value::known(r_cur));
        mask.push(Value::known(m));
        delta.push(Value::known(d));
        pub_out.push(r_cur * m);
    }

    let t0 = std::time::Instant::now();
    let mut tx = Blake2bWrite::<_, EqAffine, Challenge255<_>>::init(vec![]);
    create_proof::<IPACommitmentScheme<EqAffine>, ProverIPA<EqAffine>, _, _, _, _>(
        &params,
        &pk,
        &[CmosLivenessCircuit { raw, mask, delta }],
        &[&[&pub_out]],
        OsRng,
        &mut tx,
    )
    .map_err(|e| format!("{:?}", e))?;
    let proof = tx.finalize();
    let p_ms = t0.elapsed().as_millis();

    let t1 = std::time::Instant::now();
    let mut rx = Blake2bRead::<_, EqAffine, Challenge255<_>>::init(&proof[..]);
    let strategy = SingleStrategy::new(&params);
    verify_proof::<IPACommitmentScheme<EqAffine>, VerifierIPA<EqAffine>, _, _, _>(
        &params,
        &vk,
        strategy,
        &[&[&pub_out]],
        &mut rx,
    )
    .map_err(|e| format!("{:?}", e))?;
    Ok((proof, p_ms, t1.elapsed().as_millis()))
}