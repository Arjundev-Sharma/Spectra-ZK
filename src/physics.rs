use image::{DynamicImage, GrayImage};
use num_complex::Complex;
use rustfft::FftPlanner;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OpticalPhysicsReport {
    pub is_authentic_3d_capture: bool,
    pub fft_periodic_spike_ratio: f64,
    pub sensor_shot_noise_kurtosis: f64,
    pub failure_reason: Option<String>,
}

pub fn verify_optical_physics(img: &DynamicImage) -> OpticalPhysicsReport {
    let gray = img.to_luma8();
    let fft_spike_ratio = detect_screen_moire_fft(&gray);
    let noise_kurtosis = verify_cmos_shot_noise(&gray);

    let screen_spoof_detected = fft_spike_ratio > 6.5;
    let synthetic_noise_detected = noise_kurtosis < 1.8 || noise_kurtosis > 18.0;

    let mut failure_reason = None;
    if screen_spoof_detected {
        failure_reason = Some(format!(
            "2D-FFT Moire Anomaly (Ratio: {:.2}). Monitor sub-pixel grid detected.",
            fft_spike_ratio
        ));
    } else if synthetic_noise_detected {
        failure_reason = Some(format!(
            "Shot-Noise Failure (Kurtosis: {:.2}). Missing physical CMOS distribution.",
            noise_kurtosis
        ));
    }

    OpticalPhysicsReport {
        is_authentic_3d_capture: !screen_spoof_detected && !synthetic_noise_detected,
        fft_periodic_spike_ratio: fft_spike_ratio,
        sensor_shot_noise_kurtosis: noise_kurtosis,
        failure_reason,
    }
}

fn detect_screen_moire_fft(gray: &GrayImage) -> f64 {
    let n = 256;
    let (w, h) = gray.dimensions();
    let start_x = (w / 2).saturating_sub(n as u32 / 2);
    let start_y = (h / 2).saturating_sub(n as u32 / 2);

    let mut buffer: Vec<Complex<f64>> = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let px = (start_x + x as u32).min(w - 1);
            let py = (start_y + y as u32).min(h - 1);
            let val = gray.get_pixel(px, py)[0] as f64;
            let wx = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * x as f64 / (n - 1) as f64).cos());
            let wy = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * y as f64 / (n - 1) as f64).cos());
            buffer.push(Complex::new(val * wx * wy, 0.0));
        }
    }

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);

    for row in buffer.chunks_exact_mut(n) {
        fft.process(row);
    }

    let mut transposed = vec![Complex::new(0.0, 0.0); n * n];
    for y in 0..n {
        for x in 0..n {
            transposed[x * n + y] = buffer[y * n + x];
        }
    }

    for col in transposed.chunks_exact_mut(n) {
        fft.process(col);
    }

    let mut high_freq_magnitudes = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let sx = if x < n / 2 { x + n / 2 } else { x - n / 2 } as isize - (n as isize / 2);
            let sy = if y < n / 2 { y + n / 2 } else { y - n / 2 } as isize - (n as isize / 2);
            let radius = ((sx * sx + sy * sy) as f64).sqrt();

            if radius > (n as f64 * 0.18) && radius < (n as f64 * 0.44) {
                let mag = (transposed[y * n + x].norm() + 1.0).ln();
                high_freq_magnitudes.push(mag);
            }
        }
    }

    let count = high_freq_magnitudes.len() as f64;
    let mean: f64 = high_freq_magnitudes.iter().sum::<f64>() / count;
    let variance: f64 = high_freq_magnitudes.iter().map(|m| (m - mean).powi(2)).sum::<f64>() / count;
    let std_dev = variance.sqrt().max(1e-6);
    let max_spike = high_freq_magnitudes.into_iter().fold(0.0_f64, f64::max);

    (max_spike - mean) / std_dev
}

fn verify_cmos_shot_noise(gray: &GrayImage) -> f64 {
    let (w, h) = gray.dimensions();
    let mut residuals = Vec::new();

    for y in 1..(h - 1).min(512) {
        for x in 1..(w - 1).min(512) {
            let center = gray.get_pixel(x, y)[0] as f64;
            let north = gray.get_pixel(x, y - 1)[0] as f64;
            let south = gray.get_pixel(x, y + 1)[0] as f64;
            let east = gray.get_pixel(x + 1, y)[0] as f64;
            let west = gray.get_pixel(x - 1, y)[0] as f64;

            let noise_residual = center - 0.25 * (north + south + east + west);
            residuals.push(noise_residual);
        }
    }

    let n = residuals.len() as f64;
    let mean = residuals.iter().sum::<f64>() / n;
    let m2 = residuals.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n;
    let m4 = residuals.iter().map(|r| (r - mean).powi(4)).sum::<f64>() / n;

    if m2 < 1e-6 {
        return 0.0;
    }

    m4 / (m2 * m2)
}