from cb_lib import *

def razorback():
    top = [(7.6,8.4),(9.2,6.4),(11.2,5.6),(13.4,5.8),(15.6,7.0),(17.8,8.8),(19.8,11.0),(21.4,13.8)]
    # a ridge of bristle along the spine: spikes standing off the back
    spikes = []
    for i in range(len(top) - 1):
        (x0, y0), (x1, y1) = top[i], top[i + 1]; mx, my = (x0 + x1) / 2, (y0 + y1) / 2
        dx, dy = x1 - x0, y1 - y0; m = math.hypot(dx, dy); nx, ny = dy / m, -dx / m
        spikes += [(x0, y0), (mx + nx * 2.0 + dx * 0.3, my + ny * 2.0 + dy * 0.3)]
    spikes += [top[-1]]
    head = [(2.4,12.6),(2.8,10.8),(5.2,9.6)] + spikes + [(21.6,21.0),(8.6,21.0),(8.0,17.6),(6.8,15.6),(5.0,14.6),(3.4,14.0)]
    snout = poly([(2.4,12.4),(2.9,10.8),(5.2,10.0),(6.4,10.6),(6.4,13.4),(4.4,14.0),(2.8,13.8)])
    tusk = poly([(4.2,13.8),(3.2,12.6),(3.3,10.8),(4.2,12.0),(5.2,13.6)])
    raw('razorback', 'a: bristle  b: snout  c: tusk', [
        ('a', poly(head)), ('a-shade', poly([(14.0,8.0),(18.0,10.0),(21.4,14.0),(21.6,21.0),(13.0,21.0),(12.0,14.0)])), ('a-light', poly([(5.4,10.2),(7.8,8.8),(9.4,6.8),(8.8,9.8),(6.6,11.2)])),
        ('b', snout, True), ('c', tusk)],
        lines=['M2.6 12.8L6.2 13.2', 'M7.8 9.6Q9.0 9.0 10.2 9.6', 'M9.0 7.6L10.4 4.4M12.6 7.0L14.0 3.6'],
        fills=[eye(8.6, 10.6, 0.3), sq(3.0,11.4,0.2)], check=False)
razorback()
