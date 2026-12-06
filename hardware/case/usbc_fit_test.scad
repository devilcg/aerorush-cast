// Fit test for the snap-in USB-C socket: 1.5 mm plate, three cut-outs.
// Print, push the socket into each, then set PM_HOLE_W / PM_HOLE_H in the case.
T = 1.5; $fn = 48;
sizes = [[12.0, 6.4], [12.4, 6.6], [12.8, 7.0]];
module stadium(w, h) hull() for (x = [-w/2 + h/2, w/2 - h/2]) translate([x, 0]) circle(d = h);
difference() {
    linear_extrude(T) offset(r = 2) square([66, 20]);
    for (i = [0:2]) translate([12 + i * 21, 11, -1]) linear_extrude(T + 2) stadium(sizes[i][0], sizes[i][1]);
    for (i = [0:2]) translate([12 + i * 21, 1.5, T - 0.5]) linear_extrude(1)
        text(str(sizes[i][0], "x", sizes[i][1]), size = 2.6, halign = "center", font = "Liberation Sans:style=Bold");
}
