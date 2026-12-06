from math import isclose

def repeated_delay(raw, segments, overhead):
    return raw / segments + (segments-1)*overhead

assert isclose(repeated_delay(72, 2, 0), 36)
assert min(range(1, 9), key=lambda k: repeated_delay(72,k,8)) == 3
assert repeated_delay(72,8,8) > repeated_delay(72,3,8)
print("Best modeled segment count with repeater overhead: 3.")
