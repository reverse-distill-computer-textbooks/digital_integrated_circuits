def cost(engineering, good_die, packaging, test, units):
    return engineering + (good_die + packaging + test)*units

def low(n): return cost(20_000, 6, 1, 1, n)
def high(n): return cost(100_000, 2, 1, 1, n)
assert low(10_000) < high(10_000)
assert low(20_000) == high(20_000)
assert low(40_000) > high(40_000)
print("Break-even at 20,000 finished units.")
