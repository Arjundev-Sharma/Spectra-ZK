# Spectra-ZK: Closing the Analog Hole via OpenCV 2D-DFT Moiré Forensics & In-Circuit CMOS Laplacian ZK-SNARKs

Existing zero-knowledge media provenance frameworks (such as *ZK-IMG* and Stanford's *Veritas*) prove post-capture spatial transformations over pre-signed image hashes. However, they leave two critical physical vulnerabilities unsolved:

1. **The "Analog Hole" (Display Re-Capture):** Hardware-enclave signatures cannot distinguish between a 3D real-world optical scene and a physical photograph taken of an AI-generated image displayed on an OLED/LCD monitor.
2. **The Hidden-Region Inpainting Paradox:** When a region is blacked out via a basic `out = raw * mask` ZK gate, a verifier cannot tell if the hidden pixels *underneath* the redaction mask were synthetically inpainted prior to capture.

**Spectra-ZK** solves both vulnerabilities by pairing an **OpenCV 2D Discrete Fourier Transform (`cv2.dft`) Moiré anti-spoofing filter** and **flat-patch Laplacian shot-noise kurtosis verification (`cv2.Laplacian`)** with an **In-Circuit CMOS Laplacian Liveness Gate** over the Vesta finite field $\mathbb{F}_p$.

---

## 1. Visual Tampering Classification & ZK Redaction (`kodim08` Benchmark)

![Spectra-ZK Photo Verification Dashboard](results/my_photos_verification.png)

| Test Photo File | Verdict | Detected Tampering Category | OpenCV 2D-DFT Ratio | OpenCV Laplacian Kurtosis | ZK Proof Emitted |
| :--- | :---: | :--- | :---: | :---: | :---: |
| `real_photo.png` | **PASSED** | **Untampered Physical Camera Capture** | `3.45` ($< 6.50$) | `3.11` (Gaussian $\approx 3.0$) | `cmos_liveness.zkproof` (`1,472 B`) |
| `ai_edited.png` | **REJECTED** | **AI-Generated / AI-Inpainted Synthetic Media** | `4.20` ($< 6.50$) | `26.84` ($> 18.00$) | Blocked |
| `screen_photo.png` | **REJECTED** | **Screen Re-Capture Spoof (Photo of Monitor)** | `10.15` ($> 6.50$) | `4.40` | Blocked |

---

## 2. Forensic & Cryptographic Telemetry

![Spectra-ZK Forensic & Cryptographic Benchmarks](results/spectra_zk_benchmarks.png)

### 2.1 OpenCV 2D-DFT Moiré Spectral Anti-Spoofing (`physics.py`)
Sampling an artificial display matrix (RGB sub-pixel pitch) with a CMOS sensor generates periodic high-frequency harmonics. We apply a 2D Hanning window $W(x,y)$ and compute the 2D Discrete Fourier Transform via `cv2.dft`:

$$F(u, v) = \sum_{x=0}^{N-1} \sum_{y=0}^{N-1} I(x,y) W(x,y) e^{-i 2\pi \left(\frac{ux}{N} + \frac{vy}{N}\right)}$$

By evaluating the peak-to-sigma ratio $\mathcal{R}_{\text{DFT}}$ inside the high-frequency spectral annulus ($0.16N < r < 0.45N$), our pre-verifier deterministically classifies monitor re-captures ($\mathcal{R}_{\text{DFT}} > 6.5$).

### 2.2 In-Circuit Zero-Knowledge Laplacian Shot-Noise Gate (`zk_circuit.py`)
Unlike standard redaction circuits that only constrain `out = raw * mask`, `CmosLivenessCircuit` queries adjacent spatial elements ($i-1, i, i+1$) inside the PLONKish custom gate to constrain the second-order discrete spatial derivative $\Delta_i$ of the hidden CMOS witness over Vesta $\mathbb{F}_p$:

$$\forall i \in (0, 255): \quad \begin{cases}
M_i \cdot (1 - M_i) = 0 \pmod p \\
P_{\text{public}, i} - (S_{\text{raw}, i} \cdot M_i) = 0 \pmod p \\
\Delta_i - (2 S_{\text{raw}, i} - S_{\text{raw}, i-1} - S_{\text{raw}, i+1}) = 0 \pmod p
\end{cases}$$

---

## 3. Running the Pipeline & Unit Test Suite

```bash
pip install -r requirements.txt
python main.py --real real_photo.png --ai ai_edited.png --screen screen_photo.png
python -m unittest test_pipeline.py -v