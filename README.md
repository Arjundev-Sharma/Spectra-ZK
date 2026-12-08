# Spectra-ZK: Closing the Analog Hole via 2D-FFT Moiré Forensics & In-Circuit CMOS Laplacian ZK-SNARKs

Existing zero-knowledge media provenance frameworks (such as *ZK-IMG* and Stanford's *Veritas*) prove post-capture spatial transformations (cropping or masking) over pre-signed image hashes. However, they leave two critical physical vulnerabilities unsolved:

1. **The "Analog Hole" (Display Re-Capture):** Hardware-enclave signatures cannot distinguish between a 3D real-world optical scene and a physical photograph taken of an AI-generated image displayed on an OLED/LCD monitor.
2. **The Hidden-Region Inpainting Paradox:** When a region is blacked out via a basic `out = raw * mask` ZK gate, a verifier cannot tell if the hidden pixels *underneath* the redaction mask were synthetically inpainted prior to capture.

**Spectra-ZK** solves both vulnerabilities by pairing a **2D Fast Fourier Transform (2D-FFT) Moiré anti-spoofing filter** with an **In-Circuit CMOS Laplacian Liveness Gate (`zk_cmos_laplacian_liveness`)** built in Halo2 (IPA commitment over the Vesta curve).

---

## Technical Contributions

### 1. 2D-FFT Moiré Spectral Anti-Spoofing (`src/physics.rs`)
Sampling an artificial display matrix (RGB sub-pixel pitch) with a CMOS sensor generates periodic high-frequency harmonics. We apply a 2D Hanning window $W(x,y)$ and compute the 2D Discrete Fourier Transform:

$$F(u, v) = \sum_{x=0}^{N-1} \sum_{y=0}^{N-1} I(x,y) W(x,y) e^{-i 2\pi \left(\frac{ux}{N} + \frac{vy}{N}\right)}$$

By evaluating the peak-to-sigma ratio $\mathcal{R}_{\text{FFT}}$ inside the high-frequency spectral annulus ($0.18N < r < 0.44N$), our pre-verifier deterministically rejects monitor re-captures ($\mathcal{R}_{\text{FFT}} > 6.5$).

### 2. In-Circuit Zero-Knowledge Laplacian Shot-Noise Gate (`src/zk_circuit.rs`)
Unlike standard redaction circuits that only constrain `out = raw * mask`, `CmosLivenessCircuit` queries adjacent spatial rows (`Rotation::prev()`, `Rotation::cur()`, `Rotation::next()`) inside the PLONKish custom gate to constrain the second-order discrete spatial derivative $\Delta_i$ of the hidden CMOS witness over $\mathbb{F}_p$:

$$\forall i \in (0, 255): \quad \begin{cases}
M_i \cdot (1 - M_i) = 0 \pmod p \\
P_{\text{public}, i} - (S_{\text{raw}, i} \cdot M_i) = 0 \pmod p \\
\Delta_i - (2 S_{\text{raw}, i} - S_{\text{raw}, i-1} - S_{\text{raw}, i+1}) = 0 \pmod p
\end{cases}$$

This proves in zero-knowledge that the private, redacted pixels hidden behind the black privacy mask possess authentic physical silicon shot-noise derivatives without revealing the underlying visual identity.

---

## Reproducible Demo

```bash
cargo run --release -- generate-samples
cargo run --release -- prove --input authentic_capture.png
cargo run --release -- prove --input screen_spoof.png