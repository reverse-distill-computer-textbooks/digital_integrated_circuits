def pareto(candidates):
    return [p for p in candidates if not any(q != p and
            q[1] <= p[1] and q[2] <= p[2] and (q[1],q[2]) != (p[1],p[2])
            for q in candidates)]

points = [("fast", 2, 7), ("eco", 5, 3), ("worse", 6, 4), ("even", 4, 4)]
assert pareto(points) == [points[0],points[1],points[3]]
print(pareto(points))
