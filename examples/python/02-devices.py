from math import expm1, isclose

def diode(v, thermal=0.025, saturation=1e-12):
    return saturation * expm1(v / thermal)

def junction(v_reverse, zero_c, built_in):
    return zero_c / (1 + v_reverse / built_in) ** 0.5

assert diode(0) == 0
assert 2.7 < diode(0.525) / diode(0.5) < 2.8
assert isclose(junction(3, 2, 1), 1)
print("Current ratio:", diode(0.525) / diode(0.5))
