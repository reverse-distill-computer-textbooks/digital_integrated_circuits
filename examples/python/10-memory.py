from math import isclose

def share(cell_v, cell_c, line_v, line_c):
    return (cell_v*cell_c + line_v*line_c) / (cell_c+line_c)

hi = share(1, 1, 0.5, 9)
lo = share(0, 1, 0.5, 9)
assert isclose(hi, 0.55) and isclose(lo, 0.45)
assert hi-0.5 > 0.04 and 0.5-lo > 0.04
assert share(1, 1, 0.5, 99)-0.5 < 0.04
print("Adding bitline capacitance erodes differential read margin.")
