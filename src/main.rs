mod physics;
mod zk_circuit;

use clap::{Parser, Subcommand};
use colored::*;
use image::{DynamicImage, GrayImage, Luma, Rgba};
use rand::Rng;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use zk_circuit::TILE_LEN;

#[derive(Parser)]
#[command(name = "spectra-zk")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    GenerateSamples,
    Prove {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long, default_value = "80,80,96,96")]
        redact_box: String,
        #[arg(short, long, default_value = "redacted_verified.png")]
        output: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::GenerateSamples => generate_test_samples(),
        Commands::Prove {
            input,
            redact_box,
            output,
        } => run_pipeline(input, redact_box, output),
    }
}

fn run_pipeline(input: PathBuf, redact_box: String, output: PathBuf) {
    let img = image::open(&input).expect("Failed to open input image");

    println!("{}", "[1/3] Running 2D-FFT Moire & CMOS Shot-Noise Forensics...".yellow());
    let report = physics::verify_optical_physics(&img);

    println!("      2D-FFT Spike Ratio : {:.2}", report.fft_periodic_spike_ratio);
    println!("      Shot-Noise Kurtosis: {:.2}", report.sensor_shot_noise_kurtosis);

    if !report.is_authentic_3d_capture {
        println!("{} {}", "[REJECTED]".red().bold(), report.failure_reason.unwrap());
        std::process::exit(1);
    }
    println!("      {}", "[PASSED]".green().bold());

    println!("{}", "[2/3] Extracting Redaction Tile & Laplacian Witness...".yellow());
    let coords: Vec<u32> = redact_box
        .split(',')
        .map(|s| s.trim().parse().expect("Invalid box format"))
        .collect();
    let (rx, ry, rw, rh) = (coords[0], coords[1], coords[2], coords[3]);

    let gray = img.to_luma8();
    let mut raw_tile = [0u8; TILE_LEN];
    let mut mask_tile = [1u8; TILE_LEN];

    for i in 0..TILE_LEN {
        let tx = rx + (i as u32 % 16);
        let ty = ry + (i as u32 / 16);
        if tx < gray.width() && ty < gray.height() {
            raw_tile[i] = gray.get_pixel(tx, ty)[0];
            mask_tile[i] = 0;
        }
    }

    let mut rgba = img.to_rgba8();
    for y in ry..(ry + rh).min(rgba.height()) {
        for x in rx..(rx + rw).min(rgba.width()) {
            rgba.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
    DynamicImage::ImageRgba8(rgba)
        .save(&output)
        .expect("Failed to save output");

    println!("{}", "[3/3] Proving In-Circuit CMOS Laplacian Liveness (Halo2 IPA)...".yellow());
    match zk_circuit::prove_cmos_liveness_and_redaction(&raw_tile, &mask_tile) {
        Ok((proof, prove_ms, verify_ms)) => {
            let mut proof_file = File::create("cmos_liveness.zkproof").unwrap();
            proof_file.write_all(&proof).unwrap();

            println!("      Proving Time     : {} ms", prove_ms);
            println!("      Verification Time: {} ms", verify_ms);
            println!("      Proof Size       : {} bytes", proof.len());
            println!("{}", "[SUCCESS]".green().bold());
        }
        Err(e) => {
            println!("{} {}", "[ERROR]".red().bold(), e);
        }
    }
}

fn generate_test_samples() {
    let width = 512;
    let height = 512;
    let mut rng = rand::thread_rng();

    let mut authentic = GrayImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let base_gradient = ((x + y) as f64 / (width + height) as f64) * 180.0 + 30.0;
            let u1: f64 = rng.gen::<f64>().max(1e-7);
            let u2: f64 = rng.gen::<f64>();
            let gaussian_noise = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos() * 4.5;
            let pixel_val = (base_gradient + gaussian_noise).clamp(0.0, 255.0) as u8;
            authentic.put_pixel(x, y, Luma([pixel_val]));
        }
    }
    authentic.save("authentic_capture.png").unwrap();

    let mut spoof = GrayImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let base_gradient = ((x + y) as f64 / (width + height) as f64) * 180.0 + 30.0;
            let moire_grid = (x as f64 * 1.57).sin() * 18.0 + (y as f64 * 1.57).cos() * 18.0;
            let pixel_val = (base_gradient + moire_grid).clamp(0.0, 255.0) as u8;
            spoof.put_pixel(x, y, Luma([pixel_val]));
        }
    }
    spoof.save("screen_spoof.png").unwrap();

    println!("Generated authentic_capture.png and screen_spoof.png");
}