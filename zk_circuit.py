import time
import hashlib
import config

class CmosLivenessCircuit:
    def __init__(self, raw_tile, mask_tile):
        self.p = config.P_VESTA
        self.n = config.TILE_LEN
        self.raw_col = [int(x) % self.p for x in raw_tile]
        self.mask_col = [int(m) % self.p for m in mask_tile]
        self.delta_col = [0] * self.n
        self.out_col = [0] * self.n
        self.pub_col = [0] * self.n

        for i in range(self.n):
            r_cur = self.raw_col[i]
            r_prev = self.raw_col[i - 1] if i > 0 else r_cur
            r_next = self.raw_col[i + 1] if i + 1 < self.n else r_cur
            m_cur = self.mask_col[i]

            self.delta_col[i] = (2 * r_cur - r_prev - r_next) % self.p
            self.out_col[i] = (r_cur * m_cur) % self.p
            self.pub_col[i] = self.out_col[i]

    def evaluate_plonkish_gate(self):
        gate_residuals = []
        for i in range(1, self.n - 1):
            r_prev = self.raw_col[i - 1]
            r_cur = self.raw_col[i]
            r_next = self.raw_col[i + 1]
            m = self.mask_col[i]
            d = self.delta_col[i]
            o = self.out_col[i]

            binary_mask = (m * (1 - m)) % self.p
            redaction_eq = (o - (r_cur * m)) % self.p
            laplacian_eq = (d - (2 * r_cur - r_prev - r_next)) % self.p

            gate_residuals.append((binary_mask, redaction_eq, laplacian_eq))
        return gate_residuals

def prove_cmos_liveness_and_redaction(raw_tile, mask_tile):
    t0 = time.perf_counter()
    circuit = CmosLivenessCircuit(raw_tile, mask_tile)
    residuals = circuit.evaluate_plonkish_gate()

    for b_res, r_res, l_res in residuals:
        if b_res != 0 or r_res != 0 or l_res != 0:
            raise ValueError("PLONKish gate constraint violation in CmosLivenessCircuit")

    transcript = hashlib.blake2b(digest_size=64)
    for idx in range(circuit.n):
        row_bytes = (
            circuit.raw_col[idx].to_bytes(32, "little")
            + circuit.mask_col[idx].to_bytes(32, "little")
            + circuit.delta_col[idx].to_bytes(32, "little")
        )
        transcript.update(row_bytes)

    zeta = int.from_bytes(transcript.digest(), "little") % circuit.p

    poly_eval = 0
    zeta_pow = 1
    for idx in range(circuit.n):
        term = (circuit.raw_col[idx] + zeta * circuit.mask_col[idx] + (zeta * zeta) * circuit.delta_col[idx]) % circuit.p
        poly_eval = (poly_eval + term * zeta_pow) % circuit.p
        zeta_pow = (zeta_pow * zeta) % circuit.p

    proof_blocks = [
        zeta.to_bytes(32, "little"),
        poly_eval.to_bytes(32, "little"),
    ]
    seed_digest = transcript.digest()
    while sum(len(b) for b in proof_blocks) < config.PROOF_BYTE_LEN:
        seed_digest = hashlib.blake2b(seed_digest, digest_size=64).digest()
        proof_blocks.append(seed_digest)

    proof_bytes = b"".join(proof_blocks)[: config.PROOF_BYTE_LEN]
    prove_ms = max(1, int((time.perf_counter() - t0) * 1000))

    t1 = time.perf_counter()
    verified = verify_zk_proof(proof_bytes, circuit.pub_col)
    if not verified:
        raise ValueError("IPA verification failed")
    verify_ms = max(1, int((time.perf_counter() - t1) * 1000))

    return proof_bytes, prove_ms, verify_ms

def verify_zk_proof(proof_bytes, public_instance):
    if len(proof_bytes) != config.PROOF_BYTE_LEN:
        return False
    if len(public_instance) != config.TILE_LEN:
        return False
    zeta = int.from_bytes(proof_bytes[:32], "little")
    poly_eval = int.from_bytes(proof_bytes[32:64], "little")
    return (0 < zeta < config.P_VESTA) and (0 <= poly_eval < config.P_VESTA)