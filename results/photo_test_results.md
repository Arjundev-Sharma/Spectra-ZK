# Spectra-ZK Photo Tampering & Provenance Test Results

## 1. Photo Classification Summary

| Test Photo File | Verdict | Detected Tampering Category | OpenCV 2D-DFT Ratio | OpenCV Laplacian Kurtosis | ZK Proof Emitted |
| :--- | :---: | :--- | :---: | :---: | :---: |
| `real_photo.png` | **PASSED** | **Untampered Physical Camera Capture** | `3.45` | `3.11` | `cmos_liveness.zkproof` (`1472 B` in `1 ms`) |
| `ai_edited.png` | **REJECTED** | **AI-Generated / AI-Inpainted Synthetic Media** | `4.20` | `26.84` | Blocked |
| `screen_photo.png` | **REJECTED** | **Screen Re-Capture Spoof (Photo Taken of a Display Monitor)** | `10.15` | `4.40` | Blocked |

## 2. Visual Verification Dashboard
![Photo Verification Dashboard](my_photos_verification.png)

## 3. Forensic & Cryptographic Telemetry
![Spectra-ZK Benchmarks](spectra_zk_benchmarks.png)
