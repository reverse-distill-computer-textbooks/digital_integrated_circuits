from math import log, isclose

def crossing(r, c, fraction, rising):
    return -r*c*log(1-fraction if rising else fraction)

assert isclose(crossing(4,2,0.5,True), crossing(4,2,0.5,False))
assert crossing(4,2,0.8,True) > crossing(4,2,0.5,True)
assert crossing(2,2,0.5,False) < crossing(4,2,0.5,False)
print("Fall/rise at 50%, in normalized time:", crossing(2,2,0.5,False), crossing(4,2,0.5,True))
