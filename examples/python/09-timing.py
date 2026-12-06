def timing(period, dmax, dmin, setup, hold, skew):
    return period + skew - dmax - setup, dmin - hold - skew

assert timing(100,82,18,10,12,0) == (8,6)
assert timing(100,82,18,10,12,8) == (16,-2)
assert timing(130,82,18,10,12,8) == (46,-2)
print("Positive capture skew improves setup but costs hold time.")
