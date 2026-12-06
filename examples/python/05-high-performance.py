from math import isclose

def budget(c_f, swing_v, amps, supply_v):
    return c_f * swing_v / amps, supply_v * amps

fast = budget(2e-15, 0.2, 1e-4, 1.2)
wide = budget(2e-15, 0.4, 1e-4, 1.2)
assert isclose(wide[0], 2 * fast[0])
assert isclose(wide[1], fast[1])
print("Reduced swing halves ideal charge time without reducing bias power.")
