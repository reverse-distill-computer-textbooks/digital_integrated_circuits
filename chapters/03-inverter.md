# 3. The Inverter

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After working through this chapter you should be able to:

- Read a voltage-transfer characteristic (VTC): extract V_OH, V_OL, V_IL, V_IH and V_M, compute the noise margins, and explain why a gain above one in the transition region makes a gate regenerative.
- Derive the CMOS inverter VTC region by region, derive the switching-threshold formula, size the PMOS for a symmetric VTC (or for any target V_M), and solve the VTC numerically.
- List the capacitances that make up an inverter's load, linearise junction capacitances with K_eq, and estimate propagation delay three ways (integrated current, average current, equivalent resistance with the 0.69 = ln 2 factor).
- Size a single inverter and a chain of inverters for speed, including self-loading and the optimum number of stages.
- Compute dynamic, short-circuit and static power, the power-delay and energy-delay products, and the effect of lowering V_DD.
- Analyse the (historical) ECL inverter: differential-pair transfer curve, logic levels, noise margins, delay asymmetry and constant bias power.

Prerequisites from chapter 2: the long-channel (square-law) MOS model, body effect, junction capacitance, and the bipolar transistor in the forward-active region.

## Voltage transfer and static margins

### The VTC and the five characteristic voltages

A gate's static behaviour is captured by its **voltage-transfer characteristic** V_out = f(V_in), measured with the input held at each value long enough for everything to settle. For an inverter the curve starts high, falls through a steep transition region, and ends low.

| Symbol | Definition |
|---|---|
| V_OH | Output high level: V_out when V_in = V_OL (in practice the flat top of the curve). |
| V_OL | Output low level: V_out when V_in = V_OH. |
| V_M | Switching threshold: the point where V_out = V_in (intersection of the VTC with the line V_out = V_in). |
| V_IL | Highest input voltage still interpreted as a logic 0: the lower point where dV_out/dV_in = −1. |
| V_IH | Lowest input voltage still interpreted as a logic 1: the upper point where dV_out/dV_in = −1. |

The **logic swing** is V_OH − V_OL. Inputs between V_IL and V_IH lie in the **undefined region**; a gate behaves well only if real signals spend no time there in steady state.

### Noise margins

Noise is any unwanted voltage added to a signal between the driving gate's output and the receiving gate's input (capacitive or inductive crosstalk, supply bounce, ground offsets between gates). A signal stays correctly interpreted if, after the noise is added, it is still outside the undefined region:

```text
NM_L = V_IL − V_OL        (how much positive noise a low level can absorb)
NM_H = V_OH − V_IH        (how much negative noise a high level can absorb)
```

The usable noise immunity of the gate is min(NM_L, NM_H). A large swing does not guarantee large margins: if V_IL and V_IH sit close to one rail, one margin is large and the other small.

**Why the unity-gain points?** Suppose the input is V_in0 + v_n with small noise v_n. The output perturbation is g·v_n, where g = dV_out/dV_in. Where |g| < 1 the gate attenuates noise; where |g| > 1 it amplifies it. The points |g| = 1 are therefore the natural borders between "logic level, noise is suppressed" and "transition region, noise is amplified". (Other definitions exist; the piecewise-linear one below gives slightly different, more optimistic numbers. On an exam, state which definition you use.)

### The regenerative property

A gate is **regenerative** if a degraded input level is restored toward the nominal levels after passing through a few stages. Think of a long chain of identical inverters and iterate the VTC: v₁ = f(v₀), v₂ = f(v₁), and so on. If you plot f and its mirror image f⁻¹ on the same axes, the iteration converges to V_OH or V_OL whenever the transition region has |gain| > 1 and the level regions have |gain| < 1. The only other fixed point is V_M, and it is unstable. If instead the transition region had |gain| < 1, a perturbed signal would drift toward the middle and the logic levels would be lost after a few stages.

Numerical illustration with the sized CMOS inverter analysed later (V_DD = 5 V, λ = 0.05 V⁻¹): starting at 2.4 V (only 0.1 V below V_M), successive outputs are 3.80 V, 0.03 V, 5.00 V, 0.00 V. Starting at 1.0 V: 4.99 V, 0.00 V, 5.00 V. Two stages are enough to restore full levels.

### Fan-in, fan-out and directivity

- **Fan-out** N: the number of gate inputs connected to an output. Loading an output changes its static levels in ratioed logic (each load draws current) and always increases its capacitive load and delay. A technology's maximum fan-out is whatever keeps static levels and delays within specification.
- **Fan-in** M: the number of inputs of a gate. Large fan-in gates are slower and have worse static and dynamic behaviour (chapter 4 quantifies this).
- **Directivity**: a gate should be unidirectional, so that a change at an output does not appear at any input of the same gate. Real gates are not perfectly directive because of capacitive coupling (C_gd links input and output; this is the Miller effect seen later).

### The ideal digital gate

The idealised inverter has infinite gain in the transition region and zero gain elsewhere; V_M = V_DD/2; V_OH = V_DD and V_OL = 0, hence NM_H = NM_L = V_DD/2; infinite input resistance and zero output resistance (so fan-out costs nothing statically); and zero delay and power. Real gates are judged by how closely their VTC approximates this step.

### Worked example 3.1: margins from a piecewise-linear VTC

A gate has V_OH = 4.6 V, V_OL = 0.2 V and a transition region that is a straight line of slope −8 through V_M = 2.2 V (where V_out = V_in = 2.2 V).

With the piecewise-linear approximation, V_IL and V_IH are where the straight transition line meets the flat output levels:

```text
V_IL = V_M − (V_OH − V_M)/|g| = 2.2 − (4.6 − 2.2)/8 = 2.2 − 0.30 = 1.90 V
V_IH = V_M + (V_M − V_OL)/|g| = 2.2 + (2.2 − 0.2)/8 = 2.2 + 0.25 = 2.45 V
NM_L = V_IL − V_OL = 1.90 − 0.20 = 1.70 V
NM_H = V_OH − V_IH = 4.60 − 2.45 = 2.15 V
```

Check: V_IH − V_IL = 0.55 V, and over that interval the line falls by 8 × 0.55 = 4.4 V = V_OH − V_OL. The usable margin is 1.70 V, limited by the low side because V_M sits below mid-swing (mid-swing is 2.4 V).

### Delay definitions (used in the dynamic sections)

- t_pHL: from the 50 % point of the input transition to the 50 % point of the falling output. t_pLH: the same for the rising output.
- t_p = (t_pHL + t_pLH)/2, the average propagation delay.
- Rise and fall times t_r, t_f: 10 % to 90 % (or 90 % to 10 %) of the output swing.
- A ring oscillator of N (odd) stages oscillates with period T = 2·N·t_p, a standard way to measure t_p.

## CMOS inverter

### Operation and first-order properties

The static CMOS inverter connects an NMOS from the output to ground and a PMOS from the output to V_DD, with both gates driven by the input. For V_in = V_DD the NMOS is on and the PMOS off; for V_in = 0 the reverse. In steady state there is always a conducting path to exactly one rail and never a static path between the rails. Consequences:

- V_OH = V_DD and V_OL = 0 exactly: the swing is rail to rail.
- The logic levels do not depend on device sizes: CMOS is **ratioless**. Sizing moves only V_M and the delays.
- The steady-state output resistance is finite and low (one conducting transistor in its linear region), so the gate is robust to noise injected at the output.
- The input resistance is essentially infinite (gate oxide), so fan-out does not change static levels; it costs only capacitance, hence delay.
- No static power in the ideal device model (only leakage).

### Example process used in these notes (companion values, not from the book)

```text
V_DD = 5 V            V_Tn = 0.8 V        V_Tp = −0.8 V
k'_n = μn·C_ox = 50 μA/V²                 k'_p = μp·C_ox = 20 μA/V²   (ratio 2.5)
λ_n = λ_p = 0.05 V⁻¹ (only where stated)  L = 1 μm for all devices
I_D (sat)    = (k'/2)(W/L)(V_GS − V_T)²(1 + λV_DS)
I_D (linear) = k'(W/L)[(V_GS − V_T)V_DS − V_DS²/2](1 + λV_DS)
```

These round numbers are chosen for hand calculation and differ slightly from the illustrative process of chapter 2; only the method matters. Two inverters are used throughout: **INV-0** with (W/L)_n = (W/L)_p = 2 (unsized) and **INV-A** with (W/L)_n = 2, (W/L)_p = 5 (sized so that k_n = k_p = 100 μA/V²).

### VTC by operating regions

Write the PMOS in terms of positive quantities: V_SGp = V_DD − V_in and V_SDp = V_DD − V_out. KCL at the output gives I_Dn = I_Dp at every point. The input axis splits into five regions:

| Region | V_in range | NMOS | PMOS | Output |
|---|---|---|---|---|
| A | 0 ≤ V_in < V_Tn | off | linear | V_out = V_DD |
| B | V_Tn ≤ V_in < V_M | saturated | linear | high, falling slowly |
| C | V_in ≈ V_M | saturated | saturated | steep drop (gain limited only by λ) |
| D | V_M < V_in ≤ V_DD − abs(V_Tp) | linear | saturated | low, falling slowly |
| E | V_in > V_DD − abs(V_Tp) | linear | off | V_out = 0 |

Saturation boundaries: the NMOS is saturated when V_out ≥ V_in − V_Tn; the PMOS is saturated when V_out ≤ V_in + abs(V_Tp). These are two straight lines in the (V_in, V_out) plane, and region C is the narrow band between them.

### Switching threshold, derived

At V_in = V_out = V_M both devices are saturated (region C). Ignoring λ:

```text
(k_n/2)(V_M − V_Tn)² = (k_p/2)(V_DD − V_M − |V_Tp|)²          k_n = k'_n(W/L)_n, k_p = k'_p(W/L)_p
take square roots (both brackets positive):
V_M − V_Tn = r·(V_DD − V_M + V_Tp)                           r = √(k_p/k_n)
V_M = (V_Tn + r·(V_DD + V_Tp)) / (1 + r)
```

Checks: r = 1 with V_Tn = −V_Tp gives V_M = V_DD/2. A stronger PMOS (r > 1) pulls V_M up; a stronger NMOS pulls it down. Because r enters as a square root, V_M is only weakly sensitive to device ratios.

**Sizing for a symmetric VTC.** V_M = V_DD/2 with V_Tn = −V_Tp requires k_p = k_n, that is

```text
(W/L)_p / (W/L)_n = k'_n / k'_p = μn/μp        (2.5 in the example process)
```

**Sizing for any target V_M.** Invert the formula:

```text
k_p/k_n = ((V_M − V_Tn) / (V_DD − V_M + V_Tp))²
```

For V_M = 2.0 V in the example process: k_p/k_n = (1.2/2.2)² = 0.298, so (W/L)_p/(W/L)_n = 0.298 × 2.5 = 0.74.

Companion note: with velocity-saturated (short-channel) devices the current is nearly linear in V_GS − V_T, so V_M tracks the width ratio more directly; the qualitative conclusions are unchanged.

### V_IL and V_IH, derived for the symmetric inverter

Take k_n = k_p = k, V_Tn = −V_Tp = V_T, λ = 0. At V_IL the input is somewhat above V_T: NMOS saturated, PMOS linear.

```text
(k/2)(V_in − V_T)² = k[(V_DD − V_in − V_T)(V_DD − V_out) − (V_DD − V_out)²/2]

Differentiate w.r.t. V_in and set dV_out/dV_in = −1 (so d(V_DD − V_out)/dV_in = +1):
V_in − V_T = −(V_DD − V_out) + (V_DD − V_in − V_T) − (V_DD − V_out)
⇒ V_out = V_in + V_DD/2

Substitute a = V_DD/2 − V_in (= V_DD − V_out) and b = V_DD/2 − V_T:
(b − a)²/2 = (a + b)·a − a²/2   ⇒   b²/2 = 2ab   ⇒   a = b/4
V_IL = V_DD/2 − (V_DD/2 − V_T)/4 = (3V_DD + 2V_T)/8
By symmetry (swap the roles of the devices):  V_IH = (5V_DD − 2V_T)/8
```

For V_DD = 5 V, V_T = 0.8 V: V_IL = 2.075 V and V_IH = 2.925 V, so NM_L = NM_H = 2.075 V (41.5 % of V_DD).

### Gain at V_M and the piecewise-linear approximation

With λ ≠ 0, small-signal analysis at V_M (both devices saturated, carrying the same current I_D) gives:

```text
g = dV_out/dV_in = −(g_mn + g_mp) / (g_dsn + g_dsp)
g_m  = 2·I_D / (V_GS − V_T)                 (each device with its own overdrive)
g_ds = ∂I_D/∂V_DS = λ·I_D/(1 + λV_DS)
```

For INV-A at V_M = 2.5 V each overdrive is 1.7 V and each V_DS is 2.5 V, so g = −(2·2/1.7)/(2·0.05/1.125) = −2.353/0.0889 = −26.5. The gain is finite only because of channel-length modulation; with λ = 0 the long-channel model predicts a vertical segment.

The **piecewise-linear (PWL) approximation** replaces the VTC by three straight lines: V_OH, a line of slope g through (V_M, V_M), and V_OL. Then V_IL = V_M − (V_OH − V_M)/|g| and V_IH = V_M + (V_M − V_OL)/|g|. For INV-A: V_IL = 2.5 − 2.5/26.5 = 2.41 V and V_IH = 2.59 V. This gives NM ≈ 2.41 V, noticeably larger than the unity-gain value (1.99 V with λ, below), because the real curve bends gradually. The PWL method is quick and good for comparing designs; the unity-gain method is the conservative one.

### Numerical VTC (Python)

Once λ is included the VTC has no single closed form across all regions, but solving I_Dn = I_Dp for V_out at each V_in is easy by bisection (the current difference is monotonic in V_out). This script uses only the standard library:

```python
# Numerical VTC of a CMOS inverter, long-channel square-law model
VDD, VTN, VTP = 5.0, 0.8, -0.8          # volts
KN, KP = 50e-6 * 2, 20e-6 * 5           # k = k'·(W/L), A/V²
LAM = 0.05                              # channel-length modulation, 1/V

def ids(vgs, vds, k, vt):
    """Drain current of an NMOS-like device (use magnitudes for PMOS)."""
    if vgs <= vt:
        return 0.0                                   # cut-off
    vov = vgs - vt
    if vds < vov:                                    # linear (triode)
        return k * (vov * vds - vds * vds / 2) * (1 + LAM * vds)
    return k / 2 * vov * vov * (1 + LAM * vds)       # saturation

def vout(vin):
    """Solve I_DN(vout) = I_DP(vout) by bisection."""
    lo, hi = 0.0, VDD
    for _ in range(60):
        mid = (lo + hi) / 2
        excess = ids(vin, mid, KN, VTN) - ids(VDD - vin, VDD - mid, KP, -VTP)
        lo, hi = (lo, mid) if excess > 0 else (mid, hi)
    return (lo + hi) / 2

step = 1e-4
vin = [i * step for i in range(int(VDD / step) + 1)]
vo = [vout(v) for v in vin]
gain = [(vo[i + 1] - vo[i - 1]) / (2 * step) for i in range(1, len(vin) - 1)]
steep = [i + 1 for i, g in enumerate(gain) if g < -1]
VIL, VIH = vin[steep[0]], vin[steep[-1]]
VM = min(vin, key=lambda v: abs(vout(v) - v))
print(f"VM={VM:.3f} VIL={VIL:.3f} VIH={VIH:.3f} "
      f"NML={VIL - vo[-1]:.3f} NMH={vo[0] - VIH:.3f} max|gain|={-min(gain):.1f}")
```

Expected output (checked with Python 3):

```text
VM=2.500 VIL=1.991 VIH=3.010 NML=1.991 NMH=1.990 max|gain|=26.5
```

Setting `LAM = 0` reproduces the closed-form result V_IL = 2.075 V, V_IH = 2.925 V. The maximum gain of 26.5 matches the small-signal formula above.

### Worked example 3.2: unsized versus sized inverter

Compare INV-0 ((W/L)_p = 2) and INV-A ((W/L)_p = 5), first with λ = 0.

INV-0: k_n = 50·2 = 100 μA/V², k_p = 20·2 = 40 μA/V², r = √0.4 = 0.632.

```text
V_M = (0.8 + 0.632·(5 − 0.8)) / 1.632 = (0.8 + 2.656)/1.632 = 2.117 V
```

INV-A: k_p = 20·5 = 100 μA/V² = k_n, so r = 1 and V_M = (0.8 + 4.2)/2 = 2.5 V.

Numerical solution (the script above, with λ = 0 and λ = 0.05):

| | λ | V_M | V_IL | V_IH | NM_L | NM_H |
|---|---|---|---|---|---|---|
| INV-0 | 0 | 2.117 | 1.590 | 2.421 | 1.59 | 2.58 |
| INV-A | 0 | 2.500 | 2.075 | 2.925 | 2.08 | 2.08 |
| INV-0 | 0.05 | 2.131 | 1.509 | 2.500 | 1.51 | 2.50 |
| INV-A | 0.05 | 2.500 | 1.991 | 3.010 | 1.99 | 1.99 |

Interpretation: the unsized inverter switches early (its PMOS is weak), so its low-side margin is the limit. Sizing the PMOS by the mobility ratio equalises the margins and raises the worst-case margin from 1.59 V to 2.08 V (λ = 0). Both inverters still have V_OH = 5 V and V_OL = 0 V: the logic levels are ratioless even though V_M is not.

### Robustness to process variation and supply scaling

**Device-strength variation.** Because V_M depends on √(k_p/k_n), even a large ratio error moves V_M only moderately. For the example process (V_T = ±0.8 V, V_DD = 5 V):

| k_p/k_n | 0.5 | 0.7 | 1.0 | 1.4 | 2.0 |
|---|---|---|---|---|---|
| V_M (V) | 2.21 | 2.35 | 2.50 | 2.64 | 2.79 |

A factor-of-four spread in relative strength (0.5 to 2) shifts V_M by only ±0.29 V; the VTC stays steep and the output levels stay at the rails. A threshold shift moves V_M by roughly the size of the shift weighted by 1/(1 + r) for V_Tn and r/(1 + r) for V_Tp. This insensitivity is a major reason CMOS displaced ratioed NMOS logic: correct function does not hinge on precise sizing.

**Supply scaling.** The VTC stays well formed as V_DD drops. When V_DD < V_Tn + abs(V_Tp) the transition happens with both devices in weak inversion and the gate becomes very slow, but the gain can still exceed one. In theory a static CMOS inverter keeps working down to a supply of only a few kT/q (companion material: the classical subthreshold analysis gives a limit of order 2–4 kT/q, about 50–100 mV at room temperature). Below that the gain drops under one and regeneration is lost. In practice the limits are set by speed and leakage, not by function.

## Dynamic behaviour and propagation delay

### Capacitances of an inverter driving another inverter

Lump everything at the output node into one load capacitance C_L. For an inverter (devices 1, 2) driving another inverter (devices 3, 4) through a wire:

```text
C_L = 2·C_gd1 + 2·C_gd2 + C_db1 + C_db2 + C_w + C_g3 + C_g4
```

- **C_gd1, C_gd2 (gate–drain overlap of the driver).** During a transition the input and output move in opposite directions, so the voltage across C_gd changes by 2·V_DD (from −V_DD to +V_DD) instead of V_DD. Replacing it by a grounded capacitor therefore requires doubling it (the Miller effect). In a first-order model only the overlap part counts: the channel capacitance is mostly to the source, or absent, during the transition.
- **C_db1, C_db2 (drain–bulk junctions of the driver).** Nonlinear and voltage dependent; linearise them with K_eq (below).
- **C_w (wire).** Grows with length and dominates for long interconnect (chapter 8).
- **C_g3, C_g4 (gate capacitance of the fan-out).** Approximate each by C_ox·W·L plus the two overlaps 2·C_o·W. Simplification: the Miller effect inside the fan-out gate is ignored.

**Linearising a junction capacitance.** A junction with zero-bias capacitance C_j0 and grading coefficient m has C_j(V) = C_j0/(1 − V/φ0)^m (V is the junction voltage, negative for reverse bias). Choose a constant C_eq = K_eq·C_j0 that moves the same charge over the swing from V_low to V_high:

```text
K_eq = −φ0^m / ((V_high − V_low)(1 − m)) · [(φ0 − V_high)^(1−m) − (φ0 − V_low)^(1−m)]
```

The NMOS drain–bulk junction voltage is −V_out. For a high-to-low output transition from 5 V to 2.5 V it goes from −5 V to −2.5 V; the PMOS drain–bulk junction voltage, −(V_DD − V_out), goes from 0 V to −2.5 V. With φ0 = 0.9 V and m = 0.5: K_eq(−5 → −2.5) = 0.444 and K_eq(0 → −2.5) = 0.679. (The device with less reverse bias has the larger effective capacitance.)

### Worked example 3.3: load capacitance of INV-A driving one INV-A

Companion parameters: C_ox = 1.7 fF/μm², overlap C_o = 0.3 fF/μm per edge, C_j0 = 0.4 fF/μm² (bottom), C_jsw0 = 0.3 fF/μm (sidewall, same m for simplicity), drain extension 3 μm. W_n = 2 μm, W_p = 5 μm, L = 1 μm, wire 5 fF.

```text
Miller-doubled overlaps:  2·C_o·(W_n + W_p)            = 2·0.3·7               = 4.20 fF
NMOS drain junction:      0.4·(3·2) + 0.3·(3+3+2)      = 2.4 + 2.4             = 4.80 fF at 0 V
PMOS drain junction:      0.4·(3·5) + 0.3·(3+3+5)      = 6.0 + 3.3             = 9.30 fF at 0 V
Fan-out gate:             C_ox·7·1 + 2·C_o·7           = 11.9 + 4.2            = 16.10 fF
Wire:                                                                            5.00 fF

High-to-low: C_dbn = 0.444·4.80 = 2.13 fF, C_dbp = 0.679·9.30 = 6.32 fF
C_L(HL) = 4.20 + 2.13 + 6.32 + 16.10 + 5.00 = 33.75 fF
Low-to-high: C_dbn = 0.679·4.80 = 3.26 fF, C_dbp = 0.444·9.30 = 4.13 fF
C_L(LH) = 4.20 + 3.26 + 4.13 + 16.10 + 5.00 = 32.69 fF
```

(The sidewall perimeter counts the three diffusion edges not under the gate.) About a third of C_L (12.65 fF for HL) is the driver's own **intrinsic** capacitance (overlaps plus junctions); the rest (21.1 fF) is **extrinsic** (fan-out plus wire). This split drives the sizing discussion later.

### Propagation delay: three approaches

Assume a step input from 0 to V_DD, so the output falls from V_DD through the NMOS while the PMOS turns off instantly. Then C_L·dV_out/dt = −I_Dn(V_out).

**1. Integrate the current (exact for the model).**

```text
t_pHL = C_L · ∫ from V_DD/2 to V_DD of dV / I_Dn(V)
```

With the square law (λ = 0) and V_DD/2 < V_DD − V_Tn, the NMOS is saturated while V_out > V_DD − V_Tn and linear afterwards. Writing a = V_DD − V_Tn:

```text
saturated part:  t1 = C_L·V_Tn / ((k_n/2)·a²)
linear part:     t2 = C_L ∫ from V_DD/2 to a of dV / (k_n(aV − V²/2))
                    = (C_L/(k_n·a)) · [ln(V/(a − V/2))] from V_DD/2 to a
                    = (C_L/(k_n·a)) · ln(4a/V_DD − 1)
t_pHL = (C_L/(k_n(V_DD − V_Tn))) · [2V_Tn/(V_DD − V_Tn) + ln(4(V_DD − V_Tn)/V_DD − 1)]
```

**2. Average current.** t_pHL ≈ C_L·(V_DD/2)/I_avg, with I_avg the mean of the currents at V_out = V_DD and V_out = V_DD/2. Simple, and usually within about 5 %.

**3. Equivalent resistance and the 0.69 factor.** Replace the switched-on transistor by a linear resistor R_eq. A capacitor discharging through R from V_DD obeys V(t) = V_DD·e^(−t/RC). Setting V = V_DD/2:

```text
e^(−t/RC) = 1/2   ⇒   t = RC·ln 2 = 0.69·RC
t_pHL = 0.69·R_eqn·C_L        t_pLH = 0.69·R_eqp·C_L
90 % → 10 %: t = RC·ln(1/0.1) − RC·ln(1/0.9) = RC·ln 9 = 2.2·RC   (t_f, and likewise t_r)
```

R_eq is the transistor's V_DS/I_D averaged over the swing of interest (V_DD down to V_DD/2):

```text
R_eq = (2/V_DD) ∫ from V_DD/2 to V_DD of V/I_D(V) dV  ≈  ½·[V_DD/I_D(V_DD) + (V_DD/2)/I_D(V_DD/2)]
```

R_eq is inversely proportional to W/L and decreases as V_DD rises (to first order R_eq ∝ V_DD/(k(V_DD − V_T)²)).

### Worked example 3.4: delay of INV-A with fan-out one

NMOS: k_n = 100 μA/V², V_GS = 5 V, overdrive 4.2 V.

```text
I_D(V_DS = 5 V)   = (100μ/2)·4.2²               = 882 μA   (saturated)  → 5.67 kΩ
I_D(V_DS = 2.5 V) = 100μ·(4.2·2.5 − 2.5²/2)     = 737.5 μA (linear)     → 3.39 kΩ
R_eq (endpoint average) = (5.67 + 3.39)/2       = 4.53 kΩ
R_eq (exact average of V/I over 2.5..5 V)       = 4.39 kΩ   (numerical integration)

t_pHL (R_eq exact):      0.69·4.39 kΩ·33.75 fF  = 102 ps
t_pHL (endpoint R_eq):   0.69·4.53 kΩ·33.75 fF  = 105 ps
t_pHL (average current): 33.75 fF·2.5 V / ((882 + 737.5)/2 μA) = 104 ps
t_pHL (integrated formula): (33.75f/(100μ·4.2))·[1.6/4.2 + ln(4·4.2/5 − 1)]
                          = 80.4 ps·(0.381 + 0.858) = 99.6 ps
```

A direct numerical integration of C_L·dV/dt = −I_D(V) gives 99.6 ps, confirming the closed form. Because k_p = k_n, the PMOS has the same R_eq: t_pLH = 0.69·4.39 kΩ·32.69 fF = 99 ps, so t_p ≈ 101 ps. The same numerical integration gives a 90 %–10 % fall time of 233 ps, while 2.2·R_eq·C_L = 326 ps. The 2.2 RC rule is pessimistic here because near the bottom of the swing the transistor is less resistive than R_eq (which is averaged over the top half).

For INV-0 (W_p = 2 μm) the PMOS R_eq is 2.5 × larger, so t_pLH would be about 2.5 × t_pHL (slightly less, because the smaller PMOS also lowers C_L).

**Input slope (companion).** A finite input ramp increases the delay; a common empirical correction is t_p ≈ √(t_p,step² + (t_in/2)²), with t_in the input transition time.

## Power and sizing

### Sizing a single inverter for performance: self-loading

Split C_L = C_int + C_ext (intrinsic: the gate's own drain junctions and overlaps; extrinsic: fan-out and wire). Make every width S times larger (S is the sizing factor). Then R_eq → R_eq/S and C_int → S·C_int, while C_ext is unchanged:

```text
t_p = 0.69·(R_eq/S)·(S·C_int + C_ext) = t_p0 · (1 + C_ext/(S·C_int))
t_p0 = 0.69·R_eq·C_int      (intrinsic delay, independent of S)
```

Conclusions: upsizing helps only while C_ext dominates; the delay approaches t_p0 asymptotically; and an upsized gate presents S times more input capacitance to its own driver, so the speed-up is paid for by the previous stage. For INV-A: C_int = 12.65 fF, C_ext = 21.1 fF, t_p0 = 0.69·4.39 kΩ·12.65 fF = 38.3 ps.

| S | 1 | 2 | 3 | 5 | 10 | 100 |
|---|---|---|---|---|---|---|
| t_p (ps) | 102 | 70 | 60 | 51 | 45 | 39 |
| input C (fF) | 16 | 32 | 48 | 81 | 161 | 1610 |

**PMOS/NMOS ratio for minimum average delay (companion).** Let β = (W/L)_p/(W/L)_n and let r = R_p/R_n for equal sizes (2.5 here). For an inverter driving an identical one with negligible wire, C_L ∝ (1 + β) and t_p ∝ (1 + β)(1 + r/β). Setting the derivative to zero: 1 + r/β − (1 + β)r/β² = 0 ⇒ β² = r ⇒ β_opt = √r ≈ 1.58. The gain over β = r is small (here (1 + β)(1 + r/β) = 6.66 versus 7.00, about 5 %) and costs symmetric edges and noise margins, so symmetric sizing is often kept anyway.

### Sizing a chain of inverters for a large load

Problem: drive C_L from a gate with input capacitance C_g1, where the overall fan-out F = C_L/C_g1 may be in the hundreds or thousands. Use N inverters, with stage j larger than stage j−1 by a factor f_j. Let γ = C_int/C_g (the ratio of a gate's intrinsic output capacitance to its input capacitance; a technology constant, often close to 1). The delay of stage j is t_p0·(1 + f_j/γ), so

```text
t_p = t_p0 · Σ_j (1 + f_j/γ)       with ∏ f_j = F
```

**Equal fan-out per stage is optimal.** Minimising Σ f_j with the product fixed (Lagrange multipliers, or the AM–GM inequality) makes all f_j equal: f = F^(1/N), t_p = N·t_p0·(1 + F^(1/N)/γ).

**Optimal number of stages.** Differentiate with respect to N:

```text
∂t_p/∂N = t_p0·[1 + F^(1/N)/γ − F^(1/N)·ln F/(γN)] = 0
with f = F^(1/N), ln F/N = ln f:   f = e^(1 + γ/f)
γ = 0  ⇒ f = e = 2.718,  N = ln F            (classic result, intrinsic C ignored)
γ = 1  ⇒ f ≈ 3.59                             (practical: tapering factors of 3–5)
```

The optimum is flat: using f = 4 instead of 3.6 costs a couple of percent, while using too few stages is very costly.

### Worked example 3.5: driving a 4.1 pF load

The source is INV-A (C_g1 = 16.1 fF); the load is 256 × C_g1 ≈ 4.12 pF; t_p0 = 38.3 ps; γ = 12.65/16.1 = 0.79. Solving f = e^(1+0.79/f) gives f_opt ≈ 3.42, so N_opt = ln 256/ln 3.42 = 4.5.

| N | f | t_p/t_p0 | t_p |
|---|---|---|---|
| 1 | 256 | 327 | 12.5 ns |
| 2 | 16 | 42.7 | 1.64 ns |
| 3 | 6.35 | 27.2 | 1.04 ns |
| 4 | 4.00 | 24.4 | 0.93 ns |
| 5 | 3.03 | 24.3 | 0.93 ns |
| 6 | 2.52 | 25.2 | 0.97 ns |

Choose N = 4 (f = 4, stage sizes 1, 4, 16, 64 × INV-A) or N = 5; both give 0.93 ns, a 13 × improvement over a single stage. An inverter chain with even N preserves polarity; if the logic needs an inversion, pick the odd neighbour of the optimum (here N = 5 costs nothing).

### Dynamic power

Each time the output goes from 0 to V_DD, the supply delivers charge Q = C_L·V_DD at voltage V_DD:

```text
E_supply = ∫ V_DD·i(t) dt = V_DD·C_L·V_DD = C_L·V_DD²
E_stored on C_L = ½·C_L·V_DD²
⇒ ½·C_L·V_DD² is dissipated in the PMOS during charging (whatever its resistance)
   ½·C_L·V_DD² is dissipated in the NMOS during the following discharge
```

With f the clock frequency and α_{0→1} the probability that the output makes a 0→1 transition in a cycle (the activity factor):

```text
P_dyn = α_{0→1} · C_L · V_DD² · f
```

The energy is independent of transistor sizes and resistances; only C_L, V_DD and how often the node switches matter. The quadratic dependence on V_DD makes supply reduction the most effective lever.

Example: INV-A (C_L = 33.75 fF) toggling every cycle at 100 MHz (one 0→1 transition per period): P = 33.75 fF·25 V²·10⁸ s⁻¹ = 84 μW. With α = 0.1 it is 8.4 μW.

### Short-circuit power

With a finite input slope both transistors conduct while V_Tn < V_in < V_DD − abs(V_Tp), creating a direct current pulse from V_DD to ground. A simple estimate models it as a triangle of peak I_peak and base t_sc: E_sc ≈ V_DD·I_peak·t_sc/2 per input transition, so with two input transitions per clock period P_sc ≈ V_DD·I_peak·t_sc·f.

The classical closed form (companion: Veendrick's result) for a symmetric, **unloaded** inverter with input rise/fall time τ and period T is

```text
P_sc = (β/12)·(V_DD − 2V_T)³·(τ/T)
```

For INV-A (β = k = 100 μA/V²) at T = 10 ns: τ = 0.5 ns gives P_sc = (100μ/12)·(3.4)³·0.05 = 16.4 μW, and τ = 0.2 ns gives 6.6 μW. The unloaded formula is an upper bound: a load slows the output, so V_DS across the conducting device stays small while the input ramps, which cuts the short-circuit current. Design rule: keep input and output rise/fall times comparable; then short-circuit power is typically below 10–15 % of the dynamic power. If V_DD < V_Tn + abs(V_Tp), short-circuit current disappears entirely.

### Static (leakage) power

```text
P_stat = I_leak · V_DD
```

Sources: reverse-biased drain/source junctions (I = I_s(e^(V/V_th) − 1) ≈ −I_s), and subthreshold conduction of "off" transistors:

```text
I_D ≈ I_S·e^((V_GS − V_T)/(n·kT/q))·(1 − e^(−V_DS/(kT/q)))
subthreshold slope S = n·(kT/q)·ln 10 ≈ n·60 mV/decade at 300 K (n ≈ 1.3–1.6)
```

With S = 90 mV/decade, lowering V_T by 90 mV multiplies the off-current by ten. In a 1996-era 5 V process leakage was usually negligible; it becomes a limiting factor once V_DD and V_T are scaled down. Example: 10⁶ gates × 1 nA × 5 V = 5 mW of standby power.

Total: P = P_dyn + P_sc + P_stat.

### Power-delay and energy-delay products

- **PDP** = P_av·t_p. If the gate switches at its maximum rate f_max = 1/(2t_p), P_av = C_L·V_DD²·f_max, so PDP = C_L·V_DD²/2: the energy per switching event. For INV-A: 33.75 fF·25/2 = 0.42 pJ.
- **EDP** = PDP·t_p. PDP alone can be reduced indefinitely by lowering V_DD (at the price of speed), so EDP is the better single figure of merit. For INV-A: 0.42 pJ × 101 ps = 4.3 × 10⁻²³ J·s.

**Optimum supply for minimum EDP.** With the long-channel model t_p ∝ V_DD/(V_DD − V_T)² and E ∝ V_DD²:

```text
EDP ∝ V_DD³/(V_DD − V_T)²
d ln(EDP)/dV_DD = 3/V_DD − 2/(V_DD − V_T) = 0   ⇒   V_DD,opt = 3·V_T
(velocity-saturated devices, t_p ∝ V_DD/(V_DD − V_T):  V_DD,opt = 1.5·V_T, companion)
```

For V_T = 0.8 V (square law), relative to 5 V operation:

| V_DD | 5.0 | 3.3 | 2.4 | 1.5 | 1.2 |
|---|---|---|---|---|---|
| energy | 1.00 | 0.44 | 0.23 | 0.09 | 0.06 |
| delay | 1.00 | 1.86 | 3.31 | 10.8 | 26.5 |
| EDP | 1.00 | 0.81 | 0.76 | 0.97 | 1.52 |

### Low-power design and voltage scaling

The levers follow from P = α·C·V_DD²·f + I_leak·V_DD:

- **Lower V_DD** (a quadratic win) and recover throughput by architecture.
- **Lower C**: minimum-size devices off the critical path, short wires, fewer junctions.
- **Lower α**: avoid useless transitions (clock gating, glitch reduction, encoding; chapter 4).
- **Control leakage**: do not lower V_T further than speed requires.

### Worked example 3.6: voltage scaling with parallelism

A datapath runs at 5 V and frequency f, switching capacitance C per operation. Delay model: t ∝ V_DD/(V_DD − 0.8)².

Step 1, plain scaling to 3.3 V: the energy ratio is (3.3/5)² = 0.436 and the delay ratio is (3.3/2.5²)/(5/4.2²) = 0.528/0.283 = 1.86. Power drops to 0.436/1.86 ≈ 0.23 of the original, but only because the clock must also be slowed by 1.86: throughput is lost.

Step 2, keep the throughput with two parallel copies, each clocked at f/2, with results multiplexed. Each copy may now take twice as long: solve V/(V − 0.8)² = 2 × 5/4.2² = 0.567 ⇒ V_DD = 3.16 V. Assume duplication, multiplexing and longer wires raise the switched capacitance per operation by 15 %:

```text
P_parallel / P_original = (1.15·C)·(3.16/5)²·f / (C·f) = 1.15 × 0.400 = 0.46
```

The same throughput at 46 % of the power, paid for with roughly twice the area. Pipelining achieves a similar effect by shortening the logic depth per stage instead of duplicating it.

## ECL inverter

Emitter-coupled logic was the fastest mainstream logic family of the 1980s and early 1990s. It is taught here at the level of a 1996 course; treat it as **historical** for modern design.

### Circuit

- A **differential pair**: input transistor Q1 (base = V_in) and reference transistor Q2 (base = V_R) share a common emitter node fed by a tail current I_EE (ideally a current source; in simple gates a resistor R_EE to V_EE).
- **Collector resistors** R_C from each collector to V_CC = 0 V. Ground is the "positive" rail, and V_EE = −5.2 V is the classic supply; referencing the levels to ground makes them insensitive to noise on V_EE.
- **Emitter followers** buffer each collector: they shift the level down by one V_BE, provide a low output resistance and a large pull-up current, and give complementary outputs (Q1 side: NOR/inverting; Q2 side: OR/non-inverting). Adding transistors in parallel with Q1 makes a multi-input OR/NOR gate.

### Transfer characteristic

With the exponential law I_C = I_S·e^(V_BE/V_th), V_th = kT/q ≈ 25.85 mV at 300 K, and the emitters tied together:

```text
I_C1/I_C2 = e^((V_in − V_R)/V_th)           I_C1 + I_C2 ≈ I_EE
I_C1 = I_EE / (1 + e^(−(V_in − V_R)/V_th))
V_out,inv = −R_C·I_C1 − V_BE          (Q1 collector through its emitter follower)
```

The current steers from one side to the other within a few V_th: 90 %/10 % steering needs V_in − V_R = ±V_th·ln 9 = ±57 mV, so the whole transition is about 114 mV wide. The small-signal gain at V_in = V_R is |g| = R_C·I_EE/(4V_th).

Logic levels (emitter-follower drop V_BE ≈ 0.75 V, base currents neglected): V_OH = −V_BE (Q1 off, its collector at 0 V) and V_OL = −R_C·I_EE − V_BE. V_R is placed at mid-swing for equal noise margins; in production gates a temperature-compensated bias network generates it.

**Why no saturation.** The conducting input transistor has its base at V_OH ≈ −0.75 V and its collector at −R_C·I_EE. With a 0.8 V swing its base–collector junction is forward biased by only about 0.05 V, far from the 0.4–0.5 V where significant saturation (stored base charge) sets in. Keeping the swing small keeps the transistors out of saturation; that, together with the small swing itself, is why ECL is fast.

### Worked example 3.7: ECL inverter levels, margins, delay and power

I_EE = 2 mA, R_C = 400 Ω, V_BE = 0.75 V, V_EE = −5.2 V, two emitter followers biased at 1 mA each.

```text
swing = R_C·I_EE = 0.8 V
V_OH = −0.75 V,  V_OL = −0.8 − 0.75 = −1.55 V,  V_R = (V_OH + V_OL)/2 = −1.15 V
gain at V_R: 0.8/(4·0.02585) = 7.7

Unity-gain points: |dV_out/dV_in| = (R_C·I_EE/V_th)·s(1 − s) = 1 with s = I_C1/I_EE
s(1 − s) = 0.02585/0.8 = 0.0323  ⇒  s = 0.0334 (or 0.9666)
V_in − V_R = ±V_th·ln((1 − s)/s) = ±0.02585·ln 28.9 = ±0.087 V
V_IL = −1.237 V,  V_IH = −1.063 V
NM_L = V_IL − V_OL = −1.237 + 1.55 = 0.31 V
NM_H = V_OH − V_IH = −0.75 + 1.063 = 0.31 V
```

Margins of about 0.31 V on a 0.8 V swing are proportionally reasonable (39 % of the swing) but small in absolute terms, which is why ECL relies on a quiet ground (V_CC) and controlled-impedance interconnect. For orientation, commercial 10K-type ECL used levels of roughly −0.9 V and −1.75 V with V_R near −1.3 V (approximate figures).

Power: the currents flow whether or not the gate switches.

```text
P = |V_EE|·(I_EE + 2·I_EF) = 5.2 V·(2 + 1 + 1) mA = 20.8 mW      (independent of frequency)
```

(With a plain resistor R_EE = 1.85 kΩ instead of a current source, the tail current would vary between 2 mA and 1.78 mA as the emitter node moves from −1.5 V to −1.9 V, shifting V_OL; real gates use a transistor current source.)

Delay: the collector node swings only 0.8 V through R_C. With 0.2 pF on a collector node, t_p ≈ 0.69·400 Ω·0.2 pF ≈ 55 ps. The output is asymmetric: the emitter follower can source a large current to pull the output up quickly, but the falling edge is limited by the follower's bias current. With 1 pF of load and 1 mA of pull-down current, moving the output by half the swing takes C·ΔV/I = 1 pF·0.4 V/1 mA = 400 ps. Heavily loaded ECL outputs therefore need larger follower currents (more power) or terminated transmission lines.

### ECL versus CMOS

| | ECL (historical) | Static CMOS |
|---|---|---|
| Swing | ~0.8 V | rail to rail |
| Noise margin | ~0.3 V | ~0.4·V_DD |
| Static power | large, constant | ~0 (leakage) |
| Power vs frequency | flat | ∝ f |
| Speed (1990s) | fastest | slower but improving |
| Outputs | complementary for free | single (inverting) |

ECL's constant power compares better with CMOS only at very high switching rates; at moderate rates CMOS wins by orders of magnitude, which (with density) is why CMOS took over.

## Common mistakes / exam traps

- Defining V_IL/V_IH as the points where the curve "starts to fall". They are the dV_out/dV_in = −1 points (or the PWL intersections, if that definition is requested). Say which you use.
- Computing a noise margin as V_OH − V_OL or as V_M − V_OL. Use NM_L = V_IL − V_OL and NM_H = V_OH − V_IH, and quote the smaller one.
- Forgetting the square root in V_M: r = √(k_p/k_n), not k_p/k_n. And k includes W/L: k_p = k'_p·(W/L)_p.
- Assuming W_p = W_n gives a symmetric inverter: it needs (W/L)_p/(W/L)_n = μn/μp.
- Believing CMOS output levels depend on sizing: they do not (ratioless); V_M and the delays do.
- Using ln 2 for rise/fall times: 0.69 RC is the 50 % delay; 10 %–90 % is 2.2 RC.
- Forgetting to double C_gd (Miller), or using the zero-bias junction capacitance instead of K_eq·C_j0.
- Sizing up a gate and forgetting that its larger input capacitance loads the previous stage; or believing upsizing can push the delay below t_p0.
- Optimal tapering: f = e only if self-loading is ignored; with γ ≈ 1, f ≈ 3.6. The number of stages must be an integer and, if polarity matters, of the right parity.
- Writing P = C·V_DD²·f with no activity factor, or with α counting both edges (the supply energy is C·V² per 0→1 transition, not per edge). Likewise, the ½CV² stored energy is not the energy drawn from the supply (that is CV²).
- Applying the Veendrick short-circuit formula to a loaded gate as if exact: it is an unloaded upper bound.
- ECL: forgetting that power is drawn even when idle; forgetting the emitter-follower V_BE shift in the levels; claiming that ECL transistors saturate.

## Summary / cheat sheet

```text
Static:   NM_L = V_IL − V_OL     NM_H = V_OH − V_IH     V_IL, V_IH at gain −1
CMOS:     V_OH = V_DD, V_OL = 0 (ratioless)
          V_M = (V_Tn + r(V_DD + V_Tp))/(1 + r),  r = √(k_p/k_n), k = k'(W/L)
          symmetric: (W/L)_p/(W/L)_n = k'_n/k'_p;   V_IL = (3V_DD + 2V_T)/8,  V_IH = (5V_DD − 2V_T)/8
          gain at V_M = −(g_mn + g_mp)/(g_dsn + g_dsp),  g_m = 2I/V_ov,  g_ds ≈ λI
Load:     C_L = 2C_gdn + 2C_gdp + C_dbn + C_dbp + C_w + C_g,fanout;  C_db = K_eq·C_j0
Delay:    t_pHL = 0.69 R_eqn C_L,  t_pLH = 0.69 R_eqp C_L,  t_r,f ≈ 2.2 RC
          exact square law: t_pHL = C_L/(k_n a)·[2V_Tn/a + ln(4a/V_DD − 1)],  a = V_DD − V_Tn
Sizing:   t_p = t_p0(1 + C_ext/(S·C_int)),  t_p0 = 0.69 R_eq C_int
Chain:    t_p = N t_p0 (1 + f/γ),  f = F^(1/N),  f_opt = e^(1+γ/f)  (e for γ = 0, ≈3.6 for γ = 1)
Power:    P = α C_L V_DD² f + P_sc + I_leak V_DD;   P_sc ≤ (β/12)(V_DD − 2V_T)³ τ/T
          PDP = C_L V_DD²/2,  EDP = PDP·t_p,  V_DD,opt = 3V_T (square law), 1.5V_T (vel. sat.)
ECL:      I_C1 = I_EE/(1 + e^(−(V_in − V_R)/V_th)),  swing = R_C I_EE,  V_OH = −V_BE
          gain = R_C I_EE/(4V_th),  P = |V_EE|·(I_EE + I_EF's), constant
```

## Check yourself

Why can a 20% smaller voltage swing be attractive in a fast family? It may move less charge per transition, though valid noise margins and compatibility have to be checked.

(Elaboration: for a node of capacitance C swinging ΔV, the charge moved is C·ΔV and the time to move it with current I is C·ΔV/I, so a 20 % smaller swing cuts the charge and the delay by 20 % at constant current. ECL exploits this; the cost is that absolute noise margins shrink with the swing.)

### Practice problems

**Problem 1 (recall).** A gate has V_OH = 4.8 V, V_OL = 0.3 V, V_IL = 1.8 V and V_IH = 3.0 V. Compute the noise margins. Which side limits robustness, and is the gate regenerative if its transition-region gain is −6?

**Solution.** NM_L = 1.8 − 0.3 = 1.5 V; NM_H = 4.8 − 3.0 = 1.8 V. The low side limits it: the minimum is 1.5 V. The gain magnitude 6 > 1 between V_IL and V_IH (and |g| < 1 outside, by the definition of V_IL and V_IH), so a perturbed level is pushed back toward V_OH or V_OL after a few stages: yes, it is regenerative.

**Problem 2 (switching threshold and sizing).** V_DD = 3.3 V, V_Tn = 0.6 V, V_Tp = −0.7 V, k'_n/k'_p = 3, equal L. (a) Find V_M for W_p/W_n = 2. (b) What W_p/W_n gives V_M = V_DD/2?

**Solution.** (a) k_p/k_n = 2/3, r = √0.667 = 0.816. V_M = (0.6 + 0.816·(3.3 − 0.7))/1.816 = (0.6 + 2.123)/1.816 = 1.50 V. (b) k_p/k_n = ((1.65 − 0.6)/(3.3 − 1.65 − 0.7))² = (1.05/0.95)² = 1.222, so W_p/W_n = 1.222 × 3 = 3.67. Note the asymmetric thresholds: even k_p = k_n would not give V_DD/2, because the PMOS has the larger threshold.

**Problem 3 (gain and PWL margins).** A symmetric inverter (k_n = k_p, V_T = ±0.6 V) runs at V_DD = 3.3 V with λ = 0.1 V⁻¹. Compute the gain at V_M and the PWL V_IL and V_IH. Compare with the λ = 0 unity-gain values.

**Solution.** V_M = 1.65 V, overdrive 1.05 V and V_DS = 1.65 V for both devices. g_m/I = 2/1.05 = 1.905 V⁻¹ per device; g_ds/I = 0.1/(1 + 0.165) = 0.0858 V⁻¹ per device. g = −(2·1.905)/(2·0.0858) = −22.2. PWL: V_IL = 1.65 − 1.65/22.2 = 1.576 V and V_IH = 1.724 V. Unity gain with λ = 0: V_IL = (3·3.3 + 1.2)/8 = 1.388 V and V_IH = (16.5 − 1.2)/8 = 1.913 V. The PWL margins (1.58 V) look larger than the unity-gain ones (1.39 V); the latter are the conservative numbers.

**Problem 4 (delay).** An inverter has R_eqn = 6 kΩ and R_eqp = 15 kΩ and drives C_L = 50 fF. Find t_pHL, t_pLH and t_p. By what factor should the PMOS be widened to equalise the edges (ignore the extra capacitance), and what is the catch?

**Solution.** t_pHL = 0.69·6 kΩ·50 fF = 207 ps; t_pLH = 0.69·15 kΩ·50 fF = 518 ps; t_p = 362 ps. Widen the PMOS by 15/6 = 2.5 to make R_eqp = 6 kΩ. The catch: the wider PMOS adds drain capacitance to this node and gate capacitance to the driver, so both delays rise somewhat; the optimum for average delay is a smaller widening (about √2.5 = 1.58 times, by the β_opt argument).

**Problem 5 (self-loading).** An inverter has t_p0 = 30 ps and C_ext/C_int = 4 at unit size. Find t_p for S = 1, S = 4 and S → ∞, and the S that gives 50 ps.

**Solution.** t_p = 30·(1 + 4/S) ps: S = 1 → 150 ps; S = 4 → 60 ps; S → ∞ → 30 ps. For 50 ps: 1 + 4/S = 5/3 ⇒ S = 6. Going from S = 4 to S = 6 buys only 10 ps while adding 50 % more input load: diminishing returns.

**Problem 6 (inverter chain).** A unit inverter with C_in = 10 fF must drive 10 pF. Take γ = 1 and t_p0 = 20 ps. Find the optimum number of stages and the delay; compare with the γ = 0 rule N = ln F.

**Solution.** F = 1000. With γ = 1, f_opt ≈ 3.59 and N = ln 1000/ln 3.59 = 6.91/1.278 = 5.4. Evaluate integers with t_p = N·20·(1 + F^(1/N)) ps: N = 4: f = 5.62, 530 ps; N = 5: f = 3.98, 498 ps; N = 6: f = 3.16, 500 ps; N = 7: f = 2.68, 516 ps. Choose 5 (or 6 if an even count is needed for polarity). The γ = 0 rule gives N = ln F = 6.9 ≈ 7 stages with f ≈ e, which is about 4 % slower here: the curve is flat near the optimum.

**Problem 7 (power).** A chip has 200 000 gates, average C_L = 50 fF, α_{0→1} = 0.15, V_DD = 3.3 V, f = 100 MHz and 2 nA of leakage per gate. (a) Find the dynamic and static power. (b) The supply is lowered to 2.5 V (V_T = 0.6 V, delay ∝ V/(V − V_T)²). What is the new dynamic power at the same clock, and what is the delay penalty?

**Solution.** (a) P_dyn = 2·10⁵·0.15·50 fF·3.3²·10⁸ = 1.63 W. P_stat = 2·10⁵·2 nA·3.3 V = 1.3 mW. (b) P_dyn scales by (2.5/3.3)² = 0.574, to 0.94 W. The delay ratio is (2.5/1.9²)/(3.3/2.7²) = 0.6925/0.4527 = 1.53, so the clock can stay at 100 MHz only if the critical path had at least 53 % slack.

**Problem 8 (energy bookkeeping, conceptual).** Show that charging a capacitor C from 0 to V through any resistor from a fixed supply V dissipates ½CV² in the resistor. Then show that charging it in two steps (first from a V/2 supply, then from V) halves the dissipation.

**Solution.** The supply delivers Q = CV at voltage V, so E = CV². The capacitor stores ½CV², so ½CV² is lost in the resistor whatever its value (R only sets how fast). Two steps: in step 1 the V/2 supply delivers C·V/2 at V/2, E₁ = CV²/4; the capacitor stores CV²/8, so CV²/8 is lost. In step 2 the V supply delivers C·V/2 at V, E₂ = CV²/2; the stored energy rises from CV²/8 to CV²/2, an increase of 3CV²/8, so CV²/8 is lost. The total loss is CV²/4, half of the single-step loss. (This is the idea behind "adiabatic" charging; ordinary CMOS cannot exploit it because its supply is fixed.)

**Problem 9 (ECL).** An ECL inverter has I_EE = 1 mA, R_C = 600 Ω, V_BE = 0.75 V, V_EE = −5.2 V and two 0.5 mA emitter followers. Find the levels, V_R, the gain at V_R, V_IL, V_IH, the noise margins and the power. Is the conducting transistor saturated?

**Solution.** Swing = 0.6 V; V_OH = −0.75 V; V_OL = −1.35 V; V_R = −1.05 V. Gain = 0.6/(4·0.02585) = 5.8. Unity gain: s(1 − s) = 0.02585/0.6 = 0.0431 ⇒ s = 0.0451; offset = 0.02585·ln(0.9549/0.0451) = 0.0789 V. V_IL = −1.129 V, V_IH = −0.971 V. NM_L = −1.129 + 1.35 = 0.22 V; NM_H = −0.75 + 0.971 = 0.22 V. P = 5.2 V·(1 + 0.5 + 0.5) mA = 10.4 mW. Conducting transistor: base at −0.75 V, collector at −0.6 V, so V_BC = −0.15 V (reverse biased): not saturated. Halving the current halved the power, but the smaller swing and lower gain cut the margins from 0.31 V to 0.22 V.

## Paired lab

Measure RC rise/fall threshold times. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/03-inverter.py)
- [Rust](../examples/rust/03-inverter.rs)
