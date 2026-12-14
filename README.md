# Spectra-ZK (Prototype): Image Forensics & Finite-Field Redaction Demo

This project is a Python proof-of-concept exploring two problems with digital photo verification:
1. **Screen Re-Capture ("The Analog Hole"):** If someone displays an AI-generated image on a monitor and takes a physical photo of the screen with a camera, basic hardware signatures still sign it as a real photo.
2. **Privacy Redaction:** If you black out a region of an authentic photo for privacy (like a street sign or face), changing those pixels breaks a standard SHA-256 hash of the image.

To test a way around this, I built a small pipeline using **OpenCV (`cv2`)** for pre-capture frequency/noise checks and a **256-pixel ($16 \times 16$ tile) polynomial constraint prototype** over the Vesta prime field ($\mathbb{F}_p$).

---

## 1. Test Results on `kodim08` (Kodak-24 Suite)

I tested the script on `kodim08.png` from the Kodak Lossless True Color Suite by comparing:
* The original image (`real_photo.png`)
* An AI-inpainted version where the *"Seifenfabrikation Alfred"* wall sign was erased (`ai_edited.png`)
* A phone photo taken of a monitor displaying the AI-edited image (`screen_photo.png`)
* A redacted version where the sign is covered by a black privacy box (`redacted_verified.png`)

![Photo Verification Dashboard](results/my_photos_verification.png)

| Test Photo File | Verdict | Detected Category | OpenCV 2D-DFT Ratio | Laplacian Kurtosis | Prototype Proof |
| :--- | :---: | :--- | :---: | :---: | :---: |
| `real_photo.png` | **PASSED** | Untampered Camera Capture | `3.45` ($< 6.50$) | `3.11` | `cmos_liveness.zkproof` |
| `ai_edited.png` | **REJECTED** | AI-Inpainted / Synthetic Media | `4.20` ($< 6.50$) | `26.84` ($> 18.00$) | Blocked |
| `screen_photo.png` | **REJECTED** | Screen Re-Capture (Monitor Grid) | `10.15` ($> 6.50$) | `4.40` | Blocked |

---

## 2. How the Code Works

![Forensic & Prover Plots](results/spectra_zk_benchmarks.png)

1. **2D-DFT Screen Grid Check (`physics.py`):** Uses `cv2.dft` with a Hanning window on a $256 \times 256$ center crop. When photographing a monitor, the screen's pixel grid creates Moiré interference spikes in the high-frequency ring ($0.16N < r < 0.45N$). If the peak-to-standard-deviation ratio exceeds `6.5`, the script flags it as a screen re-capture.
2. **Flat-Patch Laplacian Noise Kurtosis (`physics.py`):** Uses `cv2.Sobel` to find the flattest $32 \times 32$ patches (avoiding sharp object edges) and applies `cv2.Laplacian` to isolate high-frequency pixel noise. Natural Gaussian sensor noise has a kurtosis ($\mu_4 / \sigma^4$) near `3.0`, whereas smoothed/inpainted images skew much higher.
3. **Toy-Scale Finite-Field Redaction Gate (`zk_circuit.py`):** To understand how PLONKish arithmetic gates work without needing 16+ GB of RAM for a full image, `zk_circuit.py` models a 256-pixel ($16 \times 16$) active tile over the Vesta scalar prime $p$ and checks three modular equations per pixel:
   * Binary mask check: $M_i (1 - M_i) \equiv 0 \pmod p$
   * Redaction check: $O_i - (R_i \cdot M_i) \equiv 0 \pmod p$
   * 1D neighbor difference check: $\Delta_i - (2 R_i - R_{i-1} - R_{i+1}) \equiv 0 \pmod p$

---

## 3. Limitations & What I Learned

* **Toy-Scale Prototype vs. Full ZK-SNARK:** I initially tried building this in Rust with the `halo2_proofs` crate, which was tough to debug and integrate with image arrays. I ported the math to Python (`zk_circuit.py`) using modular arithmetic over the Vesta prime and a Blake2b Fiat-Shamir challenge to simulate the polynomial commitment step. It is an educational proof-of-concept rather than a production elliptic-curve prover.
* **1D Tile Scope:** The constraint check only runs on a 256-pixel ($16 \times 16$) boundary tile rather than proving a full megapixel Merkle tree.
* **Threshold Sensitivity:** The `6.5` DFT threshold and kurtosis bounds work well on standard test images and close-up screen photos, though heavy JPEG compression or distant angles can blur out the Moiré grid.

## 4. Running Locally

```bash
pip install -r requirements.txt
python main.py --real real_photo.png --ai ai_edited.png --screen screen_photo.png
python -m unittest test_pipeline.py -v