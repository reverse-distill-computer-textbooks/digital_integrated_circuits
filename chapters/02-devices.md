# 2. The Devices

Independent study notes for Jan M. Rabaey’s 1996 first edition (Prentice Hall, ISBN 0131786091). Chapter order follows the [1996 publication announcement](https://web.eecs.utk.edu/~dbouldin/MUGSTUFF/NEWSLETTERS/DATA/512.html). Internal headings are original topic groupings, not a verified transcription of the book’s numbered sections. See the [author’s first-edition supplements](https://www.janrabaey.com/digital-ics) for historical device and logic-family materials.

## Learning goals

After this chapter you should be able to:

- Derive and evaluate the built-in potential, depletion width, peak field and junction capacitance of a pn junction, including the large-signal equivalent capacitance (K_eq) used for switching analysis.
- Use the ideal diode equation, the 60 mV/decade rule, and the charge-control picture of stored minority charge (diffusion capacitance, reverse recovery).
- Explain the MOS threshold voltage term by term, compute it with the body effect, and derive the long-channel current equations for the linear and saturation regions, with channel-length modulation.
- Explain velocity saturation and the other short-channel effects, apply a velocity-saturated current model, and use the subthreshold model to estimate leakage.
- Compute the gate, overlap and junction capacitances of a transistor in each operating region, and read or write a SPICE level-1 model card.
- Describe the bipolar transistor in its operating regions, use the Ebers-Moll equations, and relate transit time and junction capacitances to switching speed.
- Outline a CMOS process flow, explain latch-up, and apply lambda-based design rules to size a layout.

## Constants and the example process

All numerical examples in this chapter use the constants and the illustrative process below. The process numbers are a generic early-1990s 1.2 µm CMOS process chosen for this note (they are not taken from the book); real processes differ.

```text
Physical constants (T = 300 K)
  q = 1.602e-19 C         k = 1.381e-23 J/K        φ_T = kT/q = 25.9 mV
  ε_0 = 8.854e-14 F/cm    ε_si = 11.7·ε_0 = 1.04e-12 F/cm
  ε_ox = 3.9·ε_0 = 3.45e-13 F/cm                   n_i = 1.5e10 cm⁻³

Example process (illustrative)
  layout λ = 0.6 µm (drawn L = 2λ = 1.2 µm), lateral diffusion LD = 0.1 µm
  t_ox = 20 nm        C_ox = ε_ox/t_ox = 1.73e-7 F/cm² = 1.73 fF/µm²
  substrate N_A = 1e16 cm⁻³,  2|φ_F| = 0.70 V,  γ = 0.33 V^½
  NMOS: V_T0 = 0.75 V,  k'_n = µ_n·C_ox = 70 µA/V²   (µ_n ≈ 405 cm²/V·s)
  PMOS: V_T0 = −0.75 V, k'_p = µ_p·C_ox = 25 µA/V²
  λ (channel-length modulation) = 0.05 V⁻¹;  critical field ξ_c = 2.5 V/µm
  n+ junction: C_j0 = 0.31 fF/µm² (m = 0.5), C_jsw0 = 0.30 fF/µm (m_sw = 1/3), φ_0 = 0.87 V
  V_DD = 5 V
```

Two different lambdas appear in this subject: the layout unit λ (Process and models) and the channel-length-modulation coefficient λ (MOS transistor). The context always makes clear which is meant.

## Junctions and diodes

A depleted junction behaves as a nonlinear capacitance and rectifier. Forward current rises rapidly with voltage; reverse bias increases depletion width. Stored minority carriers after forward conduction can delay reverse recovery even if static current was described correctly.

In a digital CMOS chip, pn junctions are mostly not used as diodes at all: every source and drain region forms a reverse-biased junction with the substrate or well. Its capacitance loads every gate output, so junction capacitance is the main reason to study this section.

### Built-in potential

Join p-type silicon (acceptor density N_A) and n-type silicon (donor density N_D). Electrons diffuse from n to p and holes from p to n, leaving behind ionized donors and acceptors near the boundary: the **depletion region**. The fixed charge creates an electric field that pushes carriers back; in equilibrium drift exactly balances diffusion and a potential difference φ_0, the **built-in potential**, appears across the junction.

```text
Boltzmann relation: electron density on n side / on p side = e^(φ_0/φ_T)
  n_n ≈ N_D,   n_p ≈ n_i²/N_A
  ⇒  φ_0 = φ_T · ln( N_A·N_D / n_i² )
```

φ_0 is typically 0.6–0.9 V and cannot be measured with a voltmeter (contact potentials cancel it).

### Depletion region (abrupt junction)

Apply an external voltage V_D (positive = forward bias). Assume the depletion region is completely free of carriers, with edges at −x_p (p side) and x_n (n side).

```text
Charge neutrality:   q·N_A·x_p = q·N_D·x_n
Poisson (one dim):   dξ/dx = ρ/ε_si  ⇒ field rises linearly in each half,
                     peak at the metallurgical junction:
                     ξ_max = q·N_A·x_p/ε_si = q·N_D·x_n/ε_si
Voltage across it:   φ_0 − V_D = ξ_max·(x_n + x_p)/2     (area of the triangle)

Solving:
  W_j = x_n + x_p = √( (2ε_si/q) · (N_A + N_D)/(N_A·N_D) · (φ_0 − V_D) )
  x_n = W_j · N_A/(N_A + N_D)        x_p = W_j · N_D/(N_A + N_D)
  ξ_max = √( (2q/ε_si) · N_A·N_D/(N_A + N_D) · (φ_0 − V_D) )
  Q_j = q·N_D·x_n·A = A·√( 2ε_si·q · N_A·N_D/(N_A + N_D) · (φ_0 − V_D) )
```

The depletion region extends mostly into the lightly doped side (for an n+ region in a p substrate, almost entirely into the substrate). Reverse bias (V_D < 0) widens it in proportion to √(φ_0 − V_D).

### Junction capacitance

A change of V_D changes the depletion charge Q_j, so the junction acts as a capacitor:

```text
C_j = dQ_j/dV_D = A · √( (ε_si·q/2) · N_A·N_D/(N_A + N_D) · 1/(φ_0 − V_D) )
    = C_j0 / (1 − V_D/φ_0)^m          m = 1/2 for an abrupt junction
                                       m ≈ 1/3 for a linearly graded junction
C_j = ε_si·A / W_j                    (a parallel-plate capacitor of plate distance W_j)
```

The capacitance falls as reverse bias grows. Values are usually quoted per unit area (bottom wall) and per unit length of perimeter (sidewall).

**Large-signal equivalent capacitance.** In switching analysis the junction voltage swings over a range [V_low, V_high]. Replace the nonlinear capacitance by a linear C_eq that moves the same charge over that range:

```text
C_eq = ΔQ_j/ΔV_D = (Q_j(V_high) − Q_j(V_low)) / (V_high − V_low) = K_eq · C_j0

K_eq = −φ_0^m / ((V_high − V_low)·(1 − m)) · [ (φ_0 − V_high)^(1−m) − (φ_0 − V_low)^(1−m) ]
```

K_eq < 1 under reverse bias; it is the factor by which the zero-bias capacitance overestimates the switched charge.

#### Worked example 1: an n+/p junction

An n+ region (N_D = 1e19 cm⁻³) in a p substrate (N_A = 1e16 cm⁻³), area 10 µm × 10 µm.

```text
φ_0 = 0.0259 · ln(1e16·1e19 / (1.5e10)²) = 0.0259 · ln(4.44e14) = 0.0259 · 33.73 = 0.874 V

N_A·N_D/(N_A+N_D) = 9.99e15 cm⁻³  (≈ N_A: one-sided junction)
W_j(0)    = √(2·1.04e-12 / (1.602e-19 · 9.99e15) · 0.874)   = 0.336 µm
W_j(−2.5) = √(2·1.04e-12 / (1.602e-19 · 9.99e15) · 3.374)   = 0.661 µm
x_n(0) = 0.336 µm · 1e16/1.001e19 = 0.34 nm   (all but 0.1 % lies in the substrate)

C_j0 = ε_si/W_j(0) = 1.04e-12 / 0.336e-4 = 3.08e-8 F/cm² = 0.308 fF/µm²
C_j(−2.5) = 0.308 / √(1 + 2.5/0.874) = 0.308/1.965 = 0.157 fF/µm²

Switching 0 → −2.5 V (m = 0.5):
K_eq = −√0.874 / (2.5 · 0.5) · [ √0.874 − √3.374 ]
     = −0.935/1.25 · (0.935 − 1.837) = 0.674
C_j0 for 100 µm² = 30.8 fF;  C_eq = 0.674 · 30.8 = 20.8 fF
```

Check: integrating C_j(V) numerically from −2.5 V to 0 V and dividing by 2.5 V gives the same 20.8 fF. The example process's C_j0 = 0.31 fF/µm² comes from this calculation.

### Diode current

Under forward bias the barrier drops from φ_0 to φ_0 − V_D, and the minority-carrier densities at the edges of the depletion region rise by e^(V_D/φ_T). These excess carriers diffuse away from the junction, giving the **ideal diode equation**:

```text
I_D = I_S · (e^(V_D/φ_T) − 1)

I_S = q·A·n_i² · ( D_p/(L_p·N_D) + D_n/(L_n·N_A) )   long-diode form (L = diffusion length)
      (for a short diode, replace L_p, L_n by the neutral-region widths W_n, W_p)
```

Consequences:

- forward current grows by a factor e for every φ_T = 25.9 mV, i.e. by 10× for every φ_T·ln 10 = 59.6 mV ("60 mV per decade" at room temperature);
- for reverse bias of more than a few φ_T, I_D ≈ −I_S, tiny (real reverse currents are larger, dominated by thermal generation in the depletion region, and grow quickly with temperature);
- for hand analysis use the **constant-voltage model**: the diode is off below V_D,on and is a 0.7 V battery above it (0.6–0.8 V depending on I_S and current).

Secondary effects: **reverse breakdown** (avalanche or Zener) at large reverse voltage; **series resistance** of the neutral regions at high current; temperature: I_S rises steeply and V_D at fixed current falls by roughly 2 mV/°C.

### Stored charge, diffusion capacitance and reverse recovery

In forward bias the junction stores excess minority charge in the neutral regions. With a mean transit (or lifetime) time τ_T, the charge-control relation is

```text
Q_D = τ_T · I_D          C_d = dQ_D/dV_D = τ_T · I_D / φ_T
```

C_d appears only under forward bias and can far exceed C_j. When a forward-biased diode is switched off, the stored charge must first be removed, so a large reverse current flows for a **storage time** before the junction voltage can reverse. A standard charge-control estimate, for forward current I_F switched to reverse current I_R, is t_s ≈ τ_T · ln(1 + I_F/I_R).

#### Worked example 2: diode currents and stored charge

I_S = 1e-16 A. At V_D = 0.60, 0.66 and 0.70 V the current is 1.19 µA, 12.1 µA and 56.9 µA: the 60 mV step from 0.60 to 0.66 V gives about ×10. With τ_T = 1 ns at I_D = 1 mA: Q_D = 1 pC and C_d = 1e-9 · 1e-3 / 0.0259 = 38.7 pF, about a thousand times the junction capacitance of Worked example 1. Switching to I_R = 1 mA gives t_s ≈ 1 ns · ln 2 = 0.69 ns.

**SPICE diode model.** The main parameters are IS (saturation current), N (emission coefficient, multiplies φ_T), RS (series resistance), CJ0 (zero-bias junction capacitance), M (grading coefficient), VJ (built-in potential φ_0) and TT (transit time τ_T, giving C_d). The paired lab computes exactly the ideal current ratio I(0.525 V)/I(0.500 V) = e^(0.025/0.025) = 2.72 for φ_T = 25 mV, and C_j0/√(1 + V_R/φ_0).

## MOS transistor

Under the ideal long-channel model an NMOS with VGS>VT has a conductive channel. The small-VDS region behaves roughly resistively; saturation begins near VDS=VGS−VT. Include body effect, parasitic capacitance, and nonideal current when they directly affect margins.

### Structure and operating principle

An NMOS transistor is a p-type substrate (body, B) with two heavily doped n+ regions, source (S) and drain (D), separated by the channel region of length L and width W. Above the channel, a thin gate oxide (thickness t_ox) separates the substrate from the gate (G), usually n+ polysilicon. A PMOS is the dual: p+ source/drain in an n-type well, with all voltages and currents reversed. It is a four-terminal device; the body is tied to the most negative supply (NMOS) or the most positive supply (PMOS) so that all junctions stay reverse biased.

Raising V_GS on an NMOS takes the surface under the gate through three states:

1. **Accumulation** (V_GS strongly negative): holes are attracted to the surface.
2. **Depletion**: holes are pushed away, leaving a depletion layer of ionized acceptors whose charge balances the gate.
3. **Inversion**: once the surface potential reaches 2|φ_F| (where φ_F = φ_T·ln(N_A/n_i)), the electron density at the surface equals the hole density in the bulk. Further gate charge is balanced mainly by a thin layer of mobile electrons, the channel, which connects source and drain. The gate voltage at which this happens is the **threshold voltage V_T**.

### Threshold voltage

```text
V_T0 = φ_ms − Q_ox/C_ox + 2|φ_F| + |Q_B0|/C_ox      (NMOS, V_SB = 0)

  φ_ms     work-function difference between gate and substrate
           (≈ −(0.56 V + |φ_F|) for an n+ poly gate on a p substrate)
  Q_ox     fixed positive charge per area at the oxide-silicon interface
  2|φ_F|   surface-potential change needed to reach strong inversion
  |Q_B0| = √(2·q·N_A·ε_si·2|φ_F|)   depletion charge at the onset of inversion
```

Each term has a role: φ_ms − Q_ox/C_ox is the flat-band voltage (the gate voltage at which the silicon bands are flat); 2|φ_F| bends the bands to inversion; |Q_B0|/C_ox supplies the gate charge that balances the depletion layer. In practice V_T is set by a **threshold-adjust implant** of dose N_I (per area), which shifts V_T by about q·N_I/C_ox.

**Body effect.** With a source-to-body reverse bias V_SB, the surface must be inverted relative to the source, so the depletion charge grows to √(2qN_Aε_si(2|φ_F| + V_SB)) and

```text
V_T = V_T0 + γ · ( √(2|φ_F| + V_SB) − √(2|φ_F|) )        γ = √(2·q·ε_si·N_A) / C_ox
```

γ (the body-effect coefficient, units V^½) grows with substrate doping and oxide thickness. For a PMOS, use magnitudes: |V_T| increases with the body-to-source bias V_BS.

#### Worked example 3: computing V_T from the process

N_A = 1e16 cm⁻³, t_ox = 20 nm (C_ox = 1.73e-7 F/cm²), n+ poly gate, Q_ox = 2e10·q C/cm².

```text
φ_F   = 0.0259 · ln(1e16/1.5e10) = 0.347 V        2|φ_F| = 0.695 V
φ_ms  = −(0.56 + 0.347) = −0.907 V
|Q_B0| = √(2 · 1.602e-19 · 1e16 · 1.04e-12 · 0.695) = 4.80e-8 C/cm²
|Q_B0|/C_ox = 4.80e-8 / 1.73e-7 = 0.278 V
Q_ox/C_ox  = 2e10 · 1.602e-19 / 1.73e-7 = 0.019 V
V_T0 (no implant) = −0.907 − 0.019 + 0.695 + 0.278 = 0.047 V
```

A threshold of almost 0 V is useless for digital logic (the transistor would hardly turn off), so an acceptor (boron) implant raises it. To reach 0.75 V: N_I = (0.75 − 0.047) · 1.73e-7 / 1.602e-19 = 7.6e11 cm⁻².

Body effect: γ = √(2 · 1.602e-19 · 1.04e-12 · 1e16) / 1.73e-7 = 0.334 V^½ (rounded to 0.33 in the process table). With V_T0 = 0.75 V, 2|φ_F| = 0.70 V and γ = 0.33 V^½:

| V_SB (V) | 0 | 1 | 2.5 | 5 |
|---|---|---|---|---|
| V_T (V) | 0.750 | 0.904 | 1.064 | 1.262 |

For example, at V_SB = 2.5 V: 0.75 + 0.33·(√3.2 − √0.7) = 0.75 + 0.33·(1.789 − 0.837) = 1.064 V. This matters in practice: an NMOS whose source sits above ground (an upper transistor in a series stack, or a pass transistor) has a higher threshold and less drive.

### Long-channel current equations

**Derivation (gradual-channel approximation).** Let V(x) be the channel voltage at distance x from the source (V(0) = 0, V(L) = V_DS). Where V_GS − V(x) > V_T, the gate induces inversion charge per unit area

```text
Q_i(x) = −C_ox · (V_GS − V(x) − V_T)
electron velocity:   v_n(x) = µ_n · ξ(x) = µ_n · dV/dx
current (constant along the channel):
  I_D = −v_n(x) · Q_i(x) · W = µ_n·C_ox·W · (V_GS − V_T − V) · dV/dx
integrate x from 0 to L, V from 0 to V_DS:
  I_D · L = µ_n·C_ox·W · [ (V_GS − V_T)·V_DS − V_DS²/2 ]
```

This gives the regions of operation (k'_n = µ_n·C_ox is the process transconductance parameter; k_n = k'_n·W/L):

```text
Cutoff      V_GS < V_T:                     I_D ≈ 0   (only subthreshold current, below)

Linear      V_GS > V_T, V_DS < V_GS − V_T:
            I_D = k'_n (W/L) [ (V_GS − V_T)·V_DS − V_DS²/2 ]

Saturation  V_GS > V_T, V_DS ≥ V_GS − V_T:
            I_D = (k'_n/2) (W/L) (V_GS − V_T)² · (1 + λ·V_DS)
```

**Why saturation.** At V_DS = V_GS − V_T the inversion charge at the drain end, Q_i(L), drops to zero: the channel is **pinched off**. A larger V_DS cannot increase the current, because the extra voltage drops across a short depleted region near the drain, through which carriers are swept by the high field. The linear-region expression has its maximum exactly at V_DS = V_GS − V_T, and the saturation expression continues it horizontally.

**Channel-length modulation.** As V_DS rises beyond V_DSAT the pinch-off point moves towards the source, so the effective channel shortens by ΔL and the current rises approximately as L/(L − ΔL) ≈ 1 + λ·V_DS. λ is larger for shorter channels (roughly λ ∝ 1/L). SPICE level 1 multiplies both the linear and saturation expressions by (1 + λ·V_DS), which keeps the current continuous at V_DSAT.

**Small V_DS.** For V_DS ≪ V_GS − V_T, I_D ≈ k'_n(W/L)(V_GS − V_T)·V_DS: a resistor R_on = 1/(k'_n(W/L)(V_GS − V_T)) controlled by the gate.

**PMOS.** Use the same equations with magnitudes: |I_D| = (k'_p/2)(W/L)(|V_GS| − |V_Tp|)²(1 + λ|V_DS|) in saturation, which holds when |V_DS| ≥ |V_GS| − |V_Tp|. Current flows from source to drain. Because hole mobility is about 2–3 times lower than electron mobility (k'_p = 25 versus k'_n = 70 µA/V² here), a PMOS needs to be about 2–3 times wider to deliver the same current.

#### Worked example 4: NMOS currents with and without body effect

NMOS with W/L = 3 (W = 3 µm, L_eff = 1 µm), V_GS = 5 V, process values above. V_GS − V_T = 4.25 V.

```text
V_DS = 0.5 V (linear, 0.5 < 4.25):
  I_D = 70e-6 · 3 · (4.25·0.5 − 0.5²/2) · (1 + 0.05·0.5) = 0.431 mA
V_DS = 2 V (linear, 2 < 4.25):
  I_D = 70e-6 · 3 · (4.25·2 − 2) · (1 + 0.05·2) = 1.50 mA
V_DS = 5 V (saturation, 5 > 4.25):
  I_D = 35e-6 · 3 · 4.25² · (1 + 0.05·5) = 1.897 mA · 1.25 = 2.37 mA
R_on (small V_DS) = 1 / (70e-6 · 3 · 4.25) = 1.12 kΩ
```

With V_SB = 2.5 V the threshold is 1.064 V and V_GS − V_T = 3.936 V. The three currents become 0.397, 1.36 and 2.03 mA (V_DS = 5 V is still saturation because 5 > 3.936). The body effect costs about 8–14 % of the drive here.

### Velocity saturation and short-channel effects

**Velocity saturation.** Carrier velocity is proportional to the field only at low fields. Above a critical field it saturates at v_sat ≈ 1e7 cm/s for electrons in silicon. A common empirical model:

```text
v = µ·ξ / (1 + ξ/ξ_c)          (→ µξ at low field, → v_sat = µ·ξ_c at high field)

Repeating the gradual-channel integration with this velocity gives
  I_D = κ(V_DS) · k'_n (W/L) [ (V_GS − V_T)·V_DS − V_DS²/2 ]
  κ(V) = 1 / (1 + V/(ξ_c·L))
```

κ < 1 is the current reduction; it matters when V_DS is comparable to ξ_c·L, i.e. in short channels. Setting dI_D/dV_DS = 0 gives the saturation voltage:

```text
(V_GT − V)(1 + V/a) − (V_GT·V − V²/2)/a = 0,  with a = ξ_c·L, V_GT = V_GS − V_T
⇒ V² + 2aV − 2aV_GT = 0  ⇒  V_DSAT = ξ_c·L · ( √(1 + 2·V_GT/(ξ_c·L)) − 1 )
```

V_DSAT is always below the long-channel value V_GT. In the limit of a very short channel (ξ_c·L ≪ V_GT), V_DSAT → √(2·ξ_c·L·V_GT) is small and

```text
I_DSAT ≈ v_sat · C_ox · W · (V_GS − V_T − V_DSAT)  →  v_sat · C_ox · W · (V_GS − V_T)
```

The saturation current becomes **linear** in V_GS − V_T rather than quadratic, and **independent of L**: shortening the channel no longer increases the drive current.

#### Worked example 5: how much does velocity saturation cost?

W = 3 µm, V_GT = 2 V, k'_n = 70 µA/V², ξ_c = 2.5 V/µm (so v_sat = 405 · 2.5e4 = 1.0e7 cm/s).

```text
L = 1 µm:   ξ_c·L = 2.5 V
  V_DSAT = 2.5·(√(1 + 4/2.5) − 1) = 2.5·(1.612 − 1) = 1.531 V      (long channel: 2 V)
  κ = 1/(1 + 1.531/2.5) = 0.620
  I_DSAT = 0.620 · 70e-6 · 3 · (2·1.531 − 1.531²/2) = 0.246 mA      (long channel: 0.420 mA)

L = 0.25 µm (W/L = 12):   ξ_c·L = 0.625 V
  V_DSAT = 0.625·(√(1 + 4/0.625) − 1) = 1.075 V
  I_DSAT = 0.486 mA       (long channel: 35e-6 · 12 · 4 = 1.68 mA)
  check with the v_sat form: 1.0e7 · 1.73e-7 · 3e-4 · (2 − 1.075) = 0.485 mA
```

A 4× shorter channel gave only 0.486/0.246 = 2.0× more current, not 4×. (The numbers were checked by maximizing the κ-model current numerically.) Velocity saturation is milder in PMOS devices because holes have a higher critical field.

**Other short-channel and secondary effects** (know what each is and which way it pushes):

- **Threshold roll-off**: in short channels part of the depletion charge under the gate is supplied by the source and drain junctions, so the gate needs less charge and V_T decreases as L decreases.
- **Drain-induced barrier lowering (DIBL)**: a high V_DS lowers the source-channel barrier, so V_T decreases as V_DS increases; extreme case: **punch-through**, where source and drain depletion regions merge and the gate loses control.
- **Hot carriers**: high lateral fields give carriers enough energy to be injected into the gate oxide, shifting V_T over time (a reliability issue). Lightly doped drain (LDD) structures reduce the peak field.
- **Mobility degradation**: a high vertical field (large V_GS) scatters carriers at the surface; a common model is µ_eff = µ_0/(1 + θ·(V_GS − V_T)).
- **Narrow-channel effect**: for small W the depletion region spreads under the field oxide at the channel edges, so V_T increases as W decreases.

### Subthreshold conduction

Below V_T the current does not drop to zero abruptly. The surface is weakly inverted and the current is a diffusion current that depends exponentially on V_GS, like the collector current of a bipolar transistor:

```text
I_D ≈ I_0 · e^((V_GS − V_T)/(n·φ_T)) · (1 − e^(−V_DS/φ_T))

  n = 1 + C_d/C_ox ≥ 1   (C_d: depletion capacitance per area; n ≈ 1.2–1.6)
  I_0: current at V_GS = V_T, proportional to W/L
subthreshold slope:  S = n·φ_T·ln 10   [mV per decade of current]
```

For V_DS above about 3φ_T ≈ 0.1 V the drain factor is ≈ 1. S is at least 60 mV/decade at room temperature, whatever the technology, and grows in proportion to absolute temperature. To turn a transistor off by k decades, V_T must exceed (off-state V_GS) by k·S.

#### Worked example 6: leakage versus threshold

Take n = 1.5, so S = 1.5 · 25.9 · 2.303 = 89.5 mV/decade, and I_0 = 0.1 µA for a W/L = 3 device.

```text
V_T = 0.75 V, V_GS = 0:   I_off = 0.1 µA · 10^(−0.75/0.0895) = 0.1 µA · 10^(−8.38) ≈ 4e-16 A
V_T = 0.30 V, V_GS = 0:   I_off = 0.1 µA · 10^(−0.30/0.0895) = 0.1 µA · 10^(−3.35) ≈ 44 pA
```

44 pA per transistor looks harmless, but 10 million off transistors leak 0.44 mA continuously. This is why V_T cannot be scaled down as freely as V_DD, a tension that becomes central in low-voltage design.

### Capacitances

The dynamic behaviour of a MOS transistor is set by three groups of capacitance.

**1. Gate (channel) capacitance**, total C_g = C_ox·W·L_eff, split depending on the region:

| Region | C_GB | C_GS | C_GD |
|---|---|---|---|
| Cutoff | ≈ C_ox·W·L_eff | 0 | 0 |
| Linear | 0 | C_ox·W·L_eff/2 | C_ox·W·L_eff/2 |
| Saturation | 0 | (2/3)·C_ox·W·L_eff | 0 |

(Values exclude the overlap terms below. In cutoff the C_GB value is an upper estimate: in depletion the gate-to-body capacitance is reduced by the series depletion capacitance.) In saturation the channel is pinched off at the drain, so the drain no longer couples to the channel charge; the 2/3 follows from integrating the channel charge over the pinched-off profile. For hand calculations the gate is often modelled as a single capacitor C_g = C_ox·W·L to ground plus the overlaps.

**2. Overlap capacitances.** The source and drain diffusions extend a lateral distance x_d (≈ LD) under the gate, so L_eff = L_drawn − 2·x_d, and there is a fixed, linear overlap capacitance C_GSO = C_GDO = C_o·W with C_o = C_ox·x_d (per unit width). The gate-drain overlap capacitance between input and output of a gate is doubled by the Miller effect when both ends swing in opposite directions (Chapter 3).

**3. Junction (diffusion) capacitances** of source and drain to the body:

```text
C_diff = C_j·AREA + C_jsw·PERIMETER  = C_j·(W·L_S) + C_jsw·(2·L_S + W)
  L_S: length of the diffusion region; the gate-side edge is often excluded from
  the perimeter because the channel-stop doping is absent there.
```

Both terms are nonlinear (m = 1/2 bottom, ≈ 1/3 sidewall), so in switching analysis each is multiplied by its own K_eq.

#### Worked example 7: all the capacitances of one transistor

NMOS, W = 3 µm, drawn L = 1.2 µm, LD = 0.1 µm (L_eff = 1.0 µm), drain length L_S = 3 µm (Worked example 9 shows where these come from). The drain voltage falls from 5 V to 2.5 V (substrate at 0 V, so V_D goes from −5 to −2.5 V).

```text
Gate:      C_g = 1.73 · 3 · 1.0 = 5.18 fF
Overlap:   C_o = 1.73 fF/µm² · 0.1 µm = 0.173 fF/µm;   C_GSO = C_GDO = 0.52 fF
  saturation: C_GS = (2/3)·5.18 + 0.52 = 3.97 fF;   C_GD = 0.52 fF
  linear:     C_GS = C_GD = 2.59 + 0.52 = 3.11 fF
  total gate input capacitance for hand analysis ≈ 5.18 + 2·0.52 = 6.2 fF

Drain junction: AREA = 3·3 = 9 µm²;  PERIMETER = 2·3 + 3 = 9 µm (three sides)
  zero-bias value:  0.31·9 + 0.30·9 = 2.79 + 2.70 = 5.49 fF
  K_eq bottom (m = 1/2, φ_0 = 0.87 V, −5 → −2.5 V) = 0.438
  K_eq side   (m = 1/3)                             = 0.576
  C_eq = 0.438·2.79 + 0.576·2.70 = 1.22 + 1.56 = 2.78 fF
```

Check: integrating both nonlinear capacitances numerically over the swing gives 2.78 fF. Using the zero-bias value would overestimate the drain capacitance by 2×.

### The MOS transistor as a switch (companion material)

For digital delay estimates (Chapter 3) a conducting transistor is replaced by an equivalent resistance R_eq, the average of V_DS/I_D over the output transition from V_DD to V_DD/2. For the W/L = 3 NMOS at V_GS = 5 V, numerical averaging with the level-1 equations gives R_eq ≈ 1.72 kΩ. A widely used closed form, R_eq ≈ (3/4)·(V_DD/I_DSAT)·(1 − (7/9)·λ·V_DD), assumes the device stays saturated over the whole transition; here it gives 1.59 kΩ, about 7 % low because the device enters the linear region below V_DS = 4.25 V. R_eq is inversely proportional to W/L, which is the basis of transistor sizing.

Source and drain diffusions also add series resistance R = R_□·(L_S/W) plus contact resistance, where R_□ is the sheet resistance of the diffusion (tens of ohms per square without silicide). For the example drain (L_S/W = 1) this is tens of ohms, negligible against 1.7 kΩ, but it matters for very wide transistors with few contacts.

### SPICE level-1 model

The level-1 (Shichman–Hodges) model implements the equations above. Key parameters:

| Parameter | Meaning | Example value |
|---|---|---|
| VTO | zero-bias threshold V_T0 (V) | 0.75 |
| KP | k' = µ·C_ox (A/V²) | 70U |
| GAMMA | body-effect coefficient γ (V^½) | 0.33 |
| PHI | surface potential 2·abs(φ_F) (V) | 0.70 |
| LAMBDA | channel-length modulation (1/V) | 0.05 |
| TOX | oxide thickness (m) | 20N |
| LD | lateral diffusion (m); L_eff = L − 2·LD | 0.1U |
| UO, NSUB | mobility (cm²/V·s) and substrate doping (cm⁻³); used to compute KP, GAMMA, PHI if those are not given | |
| CGSO, CGDO | overlap capacitance per metre of width (F/m) | 0.17N |
| CJ, MJ | bottom junction capacitance (F/m²) and grading | 0.31M, 0.5 |
| CJSW, MJSW | sidewall capacitance (F/m) and grading | 0.30N, 0.33 |
| PB | junction built-in potential φ_0 (V) | 0.87 |

```spice
* Illustrative level-1 NMOS using this chapter's example process
.MODEL NEX NMOS (LEVEL=1 VTO=0.75 KP=70U GAMMA=0.33 PHI=0.70 LAMBDA=0.05
+ TOX=20N LD=0.1U CGSO=0.17N CGDO=0.17N CJ=0.31M MJ=0.5 CJSW=0.30N
+ MJSW=0.33 PB=0.87)
* drain gate source body; AD/AS in m², PD/PS in m
M1 out in 0 0 NEX W=3U L=1.2U AD=9P PD=9U AS=9P PS=9U
```

In SPICE syntax a trailing M means milli (1e-3), MEG means mega and U means micro, so CJ=0.31M is 3.1e-4 F/m² = 0.31 fF/µm². Level 1 has no velocity saturation, no subthreshold current and no short-channel threshold effects, so it overestimates the current of short-channel devices (Worked example 5) and predicts zero off-current; later levels and BSIM-type models add these effects.

## Bipolar transistor

A BJT converts a base-emitter voltage change to collector current, with finite base current. Saturating a BJT creates stored charge, which can delay turnoff; this helps explain the historical appeal of nonsaturating ECL.

(Bipolar logic is historical for most digital work today, but a 1996-edition exam covers it because ECL and BiCMOS, Chapter 5, are built on it.)

### Structure and regions

An integrated npn transistor is built vertically: an n+ emitter diffused into a thin p base, which sits in an n-type collector (an n epitaxial layer over a heavily doped n+ buried layer that lowers the collector resistance), isolated from neighbours by reverse-biased junctions or oxide. The base width W_B is very thin (a fraction of a micron), which is what makes the device fast and gives it gain.

| Region | BE junction | BC junction | Use |
|---|---|---|---|
| Forward active | forward | reverse | amplification; ECL keeps transistors here |
| Saturation | forward | forward | TTL "on" state; stores extra charge |
| Cutoff | reverse | reverse | "off" |
| Reverse active | reverse | forward | rarely used (low gain) |

### Forward-active region

Electrons injected from the emitter diffuse across the thin base and are swept into the collector by the reverse-biased BC junction:

```text
I_C = I_S · e^(V_BE/φ_T) · (1 + V_CE/V_A)     (V_A: Early voltage, base-width modulation)
I_B = I_C/β_F            I_E = I_C + I_B = I_C/α_F,   α_F = β_F/(β_F + 1)
g_m = dI_C/dV_BE = I_C/φ_T
```

As for the diode, I_C rises 10× per 60 mV of V_BE, so V_BE is nearly constant (0.7–0.8 V) over a wide range of currents. That near-constant V_BE is what ECL exploits: a differential pair steers its current completely to one side for an input difference of a few φ_T.

### Ebers-Moll model

The Ebers-Moll model describes all four regions by superposing a forward and a reverse transistor. In transport form (currents I_C into the collector, I_B into the base):

```text
I_C = I_S·(e^(V_BE/φ_T) − e^(V_BC/φ_T)) − (I_S/β_R)·(e^(V_BC/φ_T) − 1)
I_B = (I_S/β_F)·(e^(V_BE/φ_T) − 1) + (I_S/β_R)·(e^(V_BC/φ_T) − 1)
I_E = I_C + I_B
```

The classic form uses two diodes and two controlled sources: I_E = I_ES·(e^(V_BE/φ_T) − 1) − α_R·I_CS·(e^(V_BC/φ_T) − 1) and I_C = α_F·I_ES·(e^(V_BE/φ_T) − 1) − I_CS·(e^(V_BC/φ_T) − 1), with the reciprocity condition α_F·I_ES = α_R·I_CS = I_S. β_R (reverse gain) is small, typically 0.1–5, because the device is not built to work backwards.

In **saturation** both junctions are forward biased and I_C < β_F·I_B (the "forced β" I_C/I_B is below β_F). Solving the Ebers-Moll equations for V_CE = V_BE − V_BC gives

```text
V_CE,sat = φ_T · ln[ (1 + (β_forced + 1)/β_R) / (1 − β_forced/β_F) ]     β_forced = I_C/I_B
```

### Transit time, capacitances and speed

- **Forward transit time** τ_F: the injected minority charge in the base is Q_F = τ_F·I_C. For a uniform base, τ_F ≈ W_B²/(2·D_n) (D_n: electron diffusion constant in the base), so a thin base is fast.
- **Diffusion capacitance** C_D = dQ_F/dV_BE = τ_F·g_m = τ_F·I_C/φ_T, which grows with current.
- **Junction capacitances**: C_je (base-emitter), C_µ = C_jc (base-collector, Miller-multiplied in many circuits) and C_cs (collector-substrate, large in junction-isolated processes), each of the C_j0/(1 − V/φ_0)^m form.
- **Parasitic resistances**: base spreading resistance r_b, collector resistance r_c (reduced by the buried layer), emitter resistance r_e.
- **Transition frequency** (frequency at which the current gain drops to 1): f_T = g_m / (2π·(C_π + C_µ)) with C_π = C_D + C_je. At high current f_T → 1/(2π·τ_F).

**Saturation and switching.** In saturation the BC junction also injects charge, so a large excess charge accumulates in the base and collector. To turn the transistor off this charge must be removed first (a storage delay), exactly like diode reverse recovery. TTL suffered from this; Schottky TTL clamps the BC junction with a Schottky diode to prevent deep saturation, and ECL avoids saturation entirely by steering a fixed current with a limited voltage swing.

#### Worked example 8: bipolar numbers

npn with I_S = 1e-16 A, β_F = 100, β_R = 1, W_B = 0.1 µm, D_n = 5 cm²/s, C_je = 20 fF, C_µ = 10 fF.

```text
Active, I_C = 1 mA:
  V_BE = 0.0259 · ln(1e-3/1e-16) = 0.0259 · 29.93 = 0.775 V
  g_m  = 1e-3/0.0259 = 38.6 mS
  τ_F  = (0.1e-4 cm)² / (2·5 cm²/s) = 1e-11 s = 10 ps
  C_D  = 10e-12 · 38.6e-3 = 386 fF
  f_T  = 38.6e-3 / (2π · (386 + 20 + 10) fF) = 14.8 GHz   (limit 1/(2πτ_F) = 15.9 GHz)

Saturation, I_C = 1 mA with I_B = 0.1 mA (β_forced = 10):
  V_CE,sat = 0.0259 · ln[(1 + 11/1)/(1 − 10/100)] = 0.0259 · ln(13.33) = 0.067 V
```

Check: solving the two Ebers-Moll equations numerically for I_C = 1 mA, I_B = 0.1 mA gives V_BE = 0.779 V, V_BC = 0.712 V and V_CE = 0.067 V. Measured V_CE,sat is usually 0.1–0.2 V because of the collector resistance r_c, which the ideal model omits.

## Process and models

Separate model parameters (current, capacitance, leakage) from layout rules (width, spacing, enclosure). Resist using a hand model to predict the exact performance of an unfamiliar production process.

### Photolithography: the basic step

Every layer is patterned by the same cycle: grow or deposit the layer (oxide, polysilicon, metal); coat with photoresist; expose through a mask (or reticle) with ultraviolet light; develop, removing exposed (positive resist) or unexposed (negative resist) regions; etch or implant through the openings; strip the resist. Each mask level costs a full cycle and an alignment to previous levels, so process cost scales with the number of masks.

### A twin-well / n-well CMOS process flow (simplified)

1. **Start** with a p-type wafer (often a lightly doped epitaxial layer on a heavily doped substrate, which helps against latch-up).
2. **Wells**: implant and drive in the n-well where PMOS devices will sit (a twin-well process also implants a p-well, so both devices' doping can be optimized).
3. **Active areas and isolation**: pattern a nitride mask over future transistor regions and grow thick **field oxide** elsewhere (LOCOS); a channel-stop implant under the field oxide prevents parasitic channels.
4. **Threshold-adjust implants** for NMOS and PMOS (Worked example 3).
5. **Gate**: grow the thin gate oxide; deposit and pattern polysilicon (the gate mask, the most critical dimension).
6. **Source/drain**: implant n+ (with an n-select mask) and p+ (p-select). The polysilicon gate itself masks the channel, so source and drain are **self-aligned** to the gate; only the small lateral diffusion LD overlaps it. Lightly doped drain extensions with oxide spacers are added in sub-micron processes. Optionally, a silicide is formed on gates and diffusions to lower their sheet resistance.
7. **Contacts and interconnect**: deposit insulating oxide; open contact holes; deposit and pattern metal 1; repeat dielectric, vias and metal 2 (and more metal layers).
8. **Passivation**: deposit a protective overglass and open the bonding pads.

A minimal process needs about ten masks: n-well, active, poly, n-select, p-select, contact, metal 1, via, metal 2, overglass.

### Latch-up

In a bulk CMOS process the p+ source of a PMOS, the n-well, the p substrate and the n+ source of an NMOS form a pnpn structure: a parasitic vertical pnp and lateral npn transistor connected as a thyristor (SCR). If a current injected into the well or substrate (for example by an output pin pulled beyond the rails) produces a voltage drop of about 0.6–0.7 V across the well or substrate resistance, one parasitic transistor turns on, feeds base current to the other, and the loop can latch with a low-resistance path from V_DD to ground (regenerative when the loop gain β_npn·β_pnp exceeds 1). The chip may be destroyed. Remedies: frequent substrate and well contacts (taps) close to the transistors to keep the parasitic resistances low; guard rings around I/O transistors; epitaxial wafers; adequate spacing between NMOS and PMOS.

### Design rules and lambda rules

**Design rules** are the geometric constraints a layout must obey so that the circuit survives the process's limits on resolution, alignment and etch control. They come in four kinds:

- **minimum width** of a feature on one layer (too narrow may break or not print);
- **minimum spacing** between features on the same or different layers (too close may short);
- **minimum enclosure (surround)** of one layer by another, for example metal around a contact (protects against misalignment);
- **minimum extension**, for example poly beyond the edge of active, so that the transistor still has a gate after misalignment.

**Lambda (scalable) rules** express every rule as an integer multiple of a single unit λ, roughly half the minimum drawn gate length. A layout drawn in λ can be moved to a new process by changing λ alone, at the cost of being conservative for any one process. **Micron rules** give each rule its own absolute value and allow denser layouts, but they do not scale.

A representative λ rule set, in the style of the widely used MOSIS scalable rules (exact values differ between rule revisions and vendors):

| Rule | Value |
|---|---|
| active width / active spacing | 3λ / 3λ |
| poly width / poly spacing | 2λ / 2λ |
| poly extension beyond active (gate end cap) | 2λ |
| active extension beyond gate (source/drain) | 3λ |
| poly to unrelated active spacing | 1λ |
| contact size | 2λ × 2λ |
| active, poly or metal-1 enclosure of contact | 1λ |
| contact to gate spacing | 2λ |
| metal-1 width / spacing | 3λ / 3λ |
| via size; metal-2 width / spacing | 2λ × 2λ; 3λ / 4λ |
| n-well width | 10λ |

Layout is often sketched first as a **stick diagram** (coloured lines for each layer, without widths), then drawn as polygons and checked by a design-rule checker (Chapter 11).

#### Worked example 9 (lambda layout): a minimum contacted NMOS

With the rules above, build an NMOS with one contact on each side.

```text
Gate length (poly width over active)     L = 2λ
Drain/source diffusion length from the gate edge:
  contact-to-gate 2λ + contact 2λ + active enclosure 1λ   = 5λ  (≥ 3λ minimum, OK)
Active width: contact 2λ + 2·1λ enclosure                  = 4λ minimum (≥ 3λ, OK)
Total active length = 5λ + 2λ + 5λ = 12λ
Poly length = W + 2·2λ end caps
```

With λ = 0.6 µm and W chosen as 5λ: W = 3.0 µm, drawn L = 1.2 µm, L_S = 5λ = 3.0 µm. These are exactly the dimensions used in Worked examples 4 and 7: drain area 3 × 3 = 9 µm², three-sided perimeter 9 µm. Active area = 12λ × 5λ = 60λ² = 21.6 µm². Moving to λ = 0.4 µm scales every length by 2/3 and every area by 4/9: the same transistor occupies 9.6 µm² and its junction capacitance falls in proportion to its area and perimeter.

### Models versus rules

A device model (SPICE parameters) predicts electrical behaviour; design rules guarantee manufacturability. Neither implies the other: a DRC-clean layout can be too slow, and a well-simulated circuit can be unmanufacturable. Hand models such as level 1 are for understanding and first-order sizing; final numbers come from the foundry's characterized models across process corners (fast/slow NMOS and PMOS), supply voltage and temperature.

## Common mistakes / exam traps

- Using φ_T = 25.9 mV but then quoting "60 mV per decade" for a MOSFET in subthreshold: the MOS slope is n·60 mV/decade with n > 1.
- Forgetting that the depletion width and capacitance depend on φ_0 − V_D, not on V_D alone; at zero bias the junction is still depleted.
- Using the zero-bias junction capacitance in a delay calculation instead of K_eq·C_j0 (overestimates by up to 2× in Worked example 7), or using one K_eq for both bottom and sidewall.
- Mixing units: fF/µm² for C_j, fF/µm for C_jsw, F/m² and F/m in SPICE; and reading SPICE's M as mega (it is milli).
- Body effect: using V_SB with the wrong sign, or forgetting that 2|φ_F| sits under both square roots.
- Region checks: comparing V_DS with V_GS instead of with V_GS − V_T; for PMOS, forgetting to use magnitudes.
- Using the drawn length instead of L_eff = L − 2·LD in the current and gate-capacitance formulas.
- Assigning gate capacitance to C_GD in saturation (it is ≈ 0 apart from the overlap) or forgetting the overlap terms altogether.
- Assuming the drive current scales as 1/L for short channels; with velocity saturation it saturates towards v_sat·C_ox·W·(V_GS − V_T).
- Treating a transistor below V_T as perfectly off when estimating standby current of a large chip.
- Confusing the layout λ with the channel-length-modulation λ.
- Ebers-Moll: forgetting reciprocity (α_F·I_ES = α_R·I_CS), or stating that a saturated BJT has I_C = β_F·I_B.

## Summary / cheat sheet

```text
Junction      φ_0 = φ_T ln(N_A N_D / n_i²)
              W_j = √( (2ε_si/q)·(N_A+N_D)/(N_A N_D)·(φ_0 − V_D) )
              C_j = C_j0 / (1 − V_D/φ_0)^m   (m = 1/2 abrupt, 1/3 graded);  C_j = ε_si A / W_j
              K_eq = −φ_0^m/((V_h − V_l)(1−m)) · [(φ_0−V_h)^(1−m) − (φ_0−V_l)^(1−m)]
Diode         I_D = I_S (e^(V_D/φ_T) − 1);  60 mV/decade;  Q = τ_T I_D;  C_d = τ_T I_D/φ_T
MOS V_T       V_T0 = φ_ms − Q_ox/C_ox + 2|φ_F| + √(2qN_Aε_si·2|φ_F|)/C_ox
              V_T = V_T0 + γ(√(2|φ_F| + V_SB) − √(2|φ_F|)),  γ = √(2qε_siN_A)/C_ox
MOS I_D       linear:  k'(W/L)[(V_GS−V_T)V_DS − V_DS²/2] (1+λV_DS)
              sat:     (k'/2)(W/L)(V_GS−V_T)²(1+λV_DS),  V_DS ≥ V_GS − V_T
              vel-sat: ×κ(V_DS) = 1/(1 + V_DS/(ξ_c L));  V_DSAT = ξ_cL(√(1+2V_GT/(ξ_cL)) − 1)
              short-channel limit: I_DSAT ≈ v_sat C_ox W (V_GS − V_T)
Subthreshold  I_D ≈ I_0 e^((V_GS−V_T)/(nφ_T)) (1 − e^(−V_DS/φ_T));  S = n φ_T ln10 ≥ 60 mV/dec
Capacitance   C_g = C_ox W L_eff: cutoff → C_GB; linear → ½ to S, ½ to D; sat → ⅔ to S, 0 to D
              overlap C_o W each side (C_o = C_ox·LD);  C_diff = C_j·AREA + C_jsw·PERIMETER
SPICE L1      VTO KP GAMMA PHI LAMBDA TOX LD CGSO CGDO CJ MJ CJSW MJSW PB;  L_eff = L − 2LD
BJT           I_C = I_S e^(V_BE/φ_T)(1 + V_CE/V_A);  I_B = I_C/β_F;  g_m = I_C/φ_T
              τ_F ≈ W_B²/(2D_n);  C_D = τ_F g_m;  f_T = g_m / (2π(C_π + C_µ))
              V_CE,sat = φ_T ln[(1 + (β_f+1)/β_R)/(1 − β_f/β_F)]
Layout        rules: width, spacing, enclosure, extension;  λ ≈ ½ min gate length
              contacted S/D length = 5λ;  area scales as λ²
```

## Practice problems

**1. Junction.** A p+ region (N_A = 1e18 cm⁻³) sits in an n-well with N_D = 2e15 cm⁻³. (a) Find φ_0. (b) Find the depletion width at zero bias and at 3 V reverse bias. (c) Find C_j per µm² at both biases.

**Solution.** (a) φ_0 = 0.0259 · ln(1e18 · 2e15 / 2.25e20) = 0.0259 · ln(8.89e12) = 0.0259 · 29.82 = 0.772 V. (b) N_eff = N_A·N_D/(N_A + N_D) = 2.0e15 cm⁻³. W_j(0) = √(2 · 1.04e-12 · 0.772 / (1.602e-19 · 2.0e15)) = 0.707 µm; W_j(−3 V) = √(2 · 1.04e-12 · 3.772 / (1.602e-19 · 2.0e15)) = 1.56 µm, almost entirely in the well. (c) C_j = ε_si/W_j: 1.04e-12/0.707e-4 = 1.46e-8 F/cm² = 0.146 fF/µm² at zero bias and 0.066 fF/µm² at −3 V (check: 0.146/√(1 + 3/0.772) = 0.066).

**2. Diode.** A diode has I_S = 2e-17 A. (a) What current flows at 0.65 V? (b) What voltage gives 1 mA? (c) By how much must V_D rise to increase the current 10×, and what ratio does a 25 mV step give if φ_T is taken as 25 mV (as in the paired lab)?

**Solution.** (a) 2e-17 · e^(0.65/0.0259) = 2e-17 · e^25.10 = 1.59 µA. (b) V = 0.0259 · ln(1e-3/2e-17) = 0.0259 · 31.54 = 0.817 V. (c) φ_T·ln 10 = 59.6 mV; with φ_T = 25 mV a 25 mV step multiplies the current by e = 2.72, which is what the lab asserts (2.7 < ratio < 2.8).

**3. Body effect.** An NMOS has V_T0 = 0.5 V, γ = 0.45 V^½, 2|φ_F| = 0.6 V. (a) Find V_T at V_SB = 3.3 V. (b) What V_SB raises V_T by exactly 0.2 V?

**Solution.** (a) V_T = 0.5 + 0.45 · (√3.9 − √0.6) = 0.5 + 0.45 · (1.975 − 0.775) = 1.04 V. (b) Need √(0.6 + V_SB) = √0.6 + 0.2/0.45 = 0.775 + 0.444 = 1.219, so 0.6 + V_SB = 1.486 and V_SB = 0.886 V.

**4. Regions and currents.** Use the example process (k'_n = 70, k'_p = 25 µA/V², |V_T0| = 0.75 V, λ = 0.05 V⁻¹, level-1 convention with (1 + λ|V_DS|) in both regions, no body effect). Find the region and the current for: (a) NMOS W/L = 2, V_GS = 3 V, V_DS = 1 V; (b) the same NMOS with V_DS = 4 V; (c) PMOS W/L = 6, V_GS = −3 V, V_DS = −1 V; (d) NMOS with V_GS = 0.5 V.

**Solution.** (a) V_GT = 2.25 V > V_DS = 1 V: linear. I_D = 70e-6 · 2 · (2.25 · 1 − 0.5) · 1.05 = 257 µA. (b) V_DS = 4 V ≥ 2.25 V: saturation. I_D = 35e-6 · 2 · 2.25² · 1.2 = 425 µA. (c) |V_GS| − |V_Tp| = 2.25 V > |V_DS| = 1 V: linear. |I_D| = 25e-6 · 6 · (2.25 − 0.5) · 1.05 = 276 µA, flowing from source to drain. Note that W/L = 6 for the PMOS gives about the same current as W/L = 2 for the NMOS in (a), reflecting k'_n/k'_p = 2.8. (d) V_GS < V_T: cutoff; only subthreshold current flows (Problem 6).

**5. Velocity saturation.** For a device with ξ_c·L = 1 V and V_GS − V_T = 2 V, find V_DSAT and the ratio of the velocity-saturated I_DSAT to the long-channel value.

**Solution.** V_DSAT = 1 · (√(1 + 4) − 1) = 1.236 V (long channel: 2 V). κ = 1/(1 + 1.236) = 0.447. Ratio = κ · (2 · 1.236 − 1.236²/2) / (2²/2) = 0.447 · (2.472 − 0.764) / 2 = 0.382. The device delivers only 38 % of the long-channel prediction.

**6. Subthreshold.** A process has n = 1.4. (a) Find the subthreshold slope at 300 K and at 100 °C. (b) By what factor does the off-current rise if V_T is lowered by 0.25 V at 300 K?

**Solution.** (a) S = 1.4 · 25.9 mV · 2.303 = 83.5 mV/decade at 300 K. At 373 K, φ_T scales by 373/300, so S = 83.5 · 1.243 = 103.8 mV/decade. (b) 10^(0.25/0.0835) = 10^2.99 ≈ 990, about a thousand times more leakage.

**7. Drain capacitance of a PMOS.** A PMOS has W = 6 µm and drain length L_S = 3 µm. Its p+/n-well junction has C_j0 = 0.5 fF/µm² (m = 1/2), C_jsw0 = 0.35 fF/µm (m = 1/3) and φ_0 = 0.9 V; count the three non-gate sides of the perimeter. The well is at 5 V and the output rises from 0 V to 2.5 V. Find the zero-bias and the equivalent drain capacitance.

**Solution.** The junction voltage is V_out − 5 V, which goes from −5 V to −2.5 V. AREA = 18 µm²; PERIMETER = 2 · 3 + 6 = 12 µm. Zero bias: 0.5 · 18 + 0.35 · 12 = 9.0 + 4.2 = 13.2 fF. K_eq (m = 1/2, φ_0 = 0.9 V, −5 → −2.5 V) = 0.444; K_eq (m = 1/3) = 0.582. C_eq = 0.444 · 9.0 + 0.582 · 4.2 = 4.00 + 2.44 = 6.44 fF.

**8. Bipolar.** (a) By how much must V_BE change to raise I_C from 1 mA to 10 mA? (b) A transistor has W_B = 0.15 µm and D_n = 8 cm²/s. Find τ_F and the high-current limit of f_T. (c) At I_C = 2 mA with C_je = 30 fF and C_µ = 15 fF, find f_T.

**Solution.** (a) ΔV_BE = φ_T · ln 10 = 59.6 mV. (b) τ_F = (0.15e-4 cm)² / (2 · 8) = 1.41e-11 s = 14.1 ps; 1/(2π · 14.1 ps) = 11.3 GHz. (c) g_m = 2e-3/0.0259 = 77.2 mS; C_D = 14.1 ps · 77.2 mS = 1086 fF; f_T = 77.2e-3 / (2π · (1086 + 30 + 15) fF) = 10.9 GHz.

**9. Lambda rules.** In a process with λ = 0.4 µm, find the active area of a minimum contacted NMOS (one contact each side, minimum width allowed by the contact) using the rules in the table, and the length of its poly line. What happens to these numbers at λ = 0.25 µm?

**Solution.** Minimum contacted width W = 2λ contact + 2 · 1λ enclosure = 4λ = 1.6 µm. Active length = 5λ + 2λ + 5λ = 12λ = 4.8 µm, so active area = 48λ² = 7.68 µm². Poly line = W + 2 · 2λ = 8λ = 3.2 µm long, 2λ = 0.8 µm wide. At λ = 0.25 µm every length scales by 0.625 and the area by 0.39: 3.0 µm² and a poly line 2.0 µm long.

**10. SPICE card.** A level-1 NMOS has VTO = 0.8, KP = 60U, GAMMA = 0.5, PHI = 0.65, LAMBDA = 0.02, LD = 0.15U and is instantiated with W = 4.8U, L = 1.2U. Find I_D at V_GS = V_DS = 3.3 V with V_SB = 1 V. What error results if LD is ignored?

**Solution.** L_eff = 1.2 − 2 · 0.15 = 0.9 µm, so W/L_eff = 5.33. V_T = 0.8 + 0.5 · (√1.65 − √0.65) = 0.8 + 0.5 · (1.285 − 0.806) = 1.039 V; V_GT = 2.261 V < V_DS, so saturation. I_D = (60e-6/2) · 5.33 · 2.261² · (1 + 0.02 · 3.3) = 0.872 mA. Using the drawn L (W/L = 4) gives 0.654 mA, 25 % too low.

## Check yourself

Why can reverse current briefly remain large after a forward-biased junction is switched? Stored minority carriers need time to be removed.

(Quantitatively: the stored charge is Q = τ_T·I_F, and with a reverse current I_R the storage phase lasts roughly τ_T·ln(1 + I_F/I_R); see Worked example 2.)

## Paired lab

Compare ideal diode current ratios and junction capacitance. This is an original bounded teaching model using synthetic values, not a device model for fabrication or signoff.

- [Python](../examples/python/02-devices.py)
- [Rust](../examples/rust/02-devices.rs)
