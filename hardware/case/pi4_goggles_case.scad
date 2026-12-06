// Raspberry Pi 4B case for a DJI goggles -> HDMI box (YStreamer or similar)
//
//  - The Pi's own USB-C port stays open: it carries DATA to the goggles.
//  - Power comes in through a snap-in panel-mount USB-C socket with a 2-wire pigtail
//    on the back wall (behind the GPIO header): red -> GPIO pin 2 (5V),
//    black -> GPIO pin 6 (GND).
//  - Openings: 2x micro HDMI, audio, 2x USB-A + Ethernet (notched, so the board
//    drops in from above), microSD, optional 30 mm fan and a 7 mm record button.
//
// Pick the part with PART = "base" | "lid" | "both" | "assembly".
// Measure your USB-C breakout and set the BO_* values before printing.
// Pi coordinates: origin = PCB corner next to the USB-C power port,
// x along the HDMI edge (85 mm), y towards the GPIO header (56 mm).

PART = "both";

/* [Raspberry Pi 4B - official mechanical drawing] */
PCB_L = 85;   PCB_W = 56;   PCB_T = 1.4;
HOLES = [[3.5, 3.5], [61.5, 3.5], [3.5, 52.5], [61.5, 52.5]];
USBC_X = 11.2;  HDMI0_X = 26.0;  HDMI1_X = 39.5;  AUDIO_X = 53.5;
USBA_Y = [9.0, 27.0];  ETH_Y = 45.75;      // right edge
SD_Y = 28.0;                                 // left edge, under the PCB
SOC = [29, 32];                              // processor centre (fan / vents)
IO_Y0 = USBA_Y[0] - 7.5;  IO_Y1 = ETH_Y + 8.5;  // right-edge I/O opening

/* [Case] */
WALL = 2.0;  FLOOR = 2.0;  LID_T = 2.0;
GAP = 1.0;                // board to inner wall
BACK_GAP = 10.0;          // extra room behind the GPIO header for the power breakout
STANDOFF_H = 4.0;  STANDOFF_D = 6.0;
SCREW_HOLE = 2.2;         // M2.5 self-tapping; 3.6 for heat-set inserts
ABOVE_PCB = 19.0;         // base wall height above the PCB (USB-A stack ~16, dupont plugs)
JACK_TOP = 16.3;          // top of the USB-A stack above the PCB
CORNER_R = 3;
FIT = 0.25;               // lid lip clearance
LIP_H = 3;

/* [Power socket: snap-in panel USB-C with pigtail - MEASURE YOURS] */
// Seller drawing: oval flange 15.5 x 9 mm, 11 mm deep incl. flange, 105 mm leads.
// The panel cut-out is not given: 12.4 x 6.6 is estimated from the photo -
// measure the body just behind the flange and set PM_HOLE_W / PM_HOLE_H.
BO_X = 32;                // centre along the back wall (Pi x), behind the GPIO header
BO_Z_ABOVE_PCB = 11.5;    // centre height above the PCB top
PM_HOLE_W = 12.4;  PM_HOLE_H = 6.6;      // panel cut-out (stadium shape)
PM_FLANGE_W = 15.5; PM_FLANGE_H = 9.0;   // outer flange, for the recess around the hole
PM_PANEL_T = 1.5;         // wall thickness the snap clips grip (wall is thinned locally)

/* [Options] */
FAN = true;               // 30 mm fan grille + 24 mm screw holes in the lid
BUTTON = true;            // 7 mm hole for a momentary panel button
LABELS = true;

$fn = 40;
eps = 0.01;

// derived
IN_X0 = -GAP;  IN_X1 = PCB_L + GAP;
IN_Y0 = -GAP;  IN_Y1 = PCB_W + BACK_GAP;
PCB_Z = FLOOR + STANDOFF_H;            // PCB underside
TOP_Z = PCB_Z + PCB_T;                 // PCB top
BASE_H = TOP_Z + ABOVE_PCB;
OUT = [IN_X0 - WALL, IN_Y0 - WALL, IN_X1 + WALL, IN_Y1 + WALL];

module rbox(x0, y0, x1, y1, h, r) {
    hull() for (x = [x0 + r, x1 - r], y = [y0 + r, y1 - r])
        translate([x, y, 0]) cylinder(r = r, h = h);
}
module rslot(w, h, d, r = 1.2) {       // rounded rectangle along +y, centred in x/z
    hull() for (x = [-w/2 + r, w/2 - r], z = [-h/2 + r, h/2 - r])
        translate([x, 0, z]) rotate([-90, 0, 0]) cylinder(r = r, h = d);
}

// ---------------------------------------------------------------- base
module base() {
    difference() {
        union() {
            difference() {
                rbox(OUT[0], OUT[1], OUT[2], OUT[3], BASE_H, CORNER_R);
                translate([0, 0, FLOOR]) rbox(IN_X0, IN_Y0, IN_X1, IN_Y1, BASE_H, max(0.5, CORNER_R - WALL));
            }
            for (h = HOLES) translate([h[0], h[1], 0])
                cylinder(d = STANDOFF_D, h = PCB_Z);
        }
        // standoff screw holes
        for (h = HOLES) translate([h[0], h[1], FLOOR - 0.6]) cylinder(d = SCREW_HOLE, h = STANDOFF_H + 1);

        // front edge (y = 0): USB-C (goggles data), 2x micro HDMI, audio
        translate([USBC_X, OUT[1] - eps, TOP_Z + 1.6]) rslot(13.0, 7.5, WALL + 2);
        for (x = [HDMI0_X, HDMI1_X]) translate([x, OUT[1] - eps, TOP_Z + 1.7]) rslot(11.5, 8.0, WALL + 2);
        translate([AUDIO_X, OUT[1] - eps, TOP_Z + 3.0]) rotate([-90, 0, 0]) cylinder(d = 7.5, h = WALL + 2);

        // right edge: one opening for USB-A x2 + Ethernet, open to the top so the
        // board drops in; the lid closes it above the jacks
        translate([IN_X1 - 1, IO_Y0, TOP_Z - 0.8]) cube([WALL + 2, IO_Y1 - IO_Y0, BASE_H]);

        // left edge: microSD slot (under the PCB) + finger notch
        translate([OUT[0] - eps, SD_Y - 7, PCB_Z - 3.2]) cube([WALL + 2, 14, 3.6]);
        // back wall: snap-in USB-C power socket
        translate([BO_X, OUT[3] + eps, TOP_Z + BO_Z_ABOVE_PCB])
            rotate([0, 0, 180]) rslot(PM_HOLE_W, PM_HOLE_H, WALL + 2, PM_HOLE_H / 2 - 0.01);
        // thin the wall from the inside so the clips can grip
        translate([BO_X, IN_Y1 - eps, TOP_Z + BO_Z_ABOVE_PCB])
            rslot(PM_FLANGE_W + 3, PM_FLANGE_H + 3, WALL - PM_PANEL_T + eps, 2);

        // floor vents under the board
        for (i = [0:5]) translate([18 + i * 8, 14, -eps]) hull() {
            cylinder(d = 3, h = FLOOR + 1);
            translate([0, 28, 0]) cylinder(d = 3, h = FLOOR + 1);
        }

        if (LABELS) {
            engrave_front("GOGGLES", USBC_X);
            engrave_front("HDMI", (HDMI0_X + HDMI1_X) / 2);
            translate([BO_X, OUT[3] - 0.6, TOP_Z + BO_Z_ABOVE_PCB - PM_FLANGE_H / 2 - 3.2])
                rotate([90, 0, 180]) linear_extrude(1)
                text("5V IN", size = 3.2, halign = "center", valign = "center", font = "Liberation Sans:style=Bold");
        }
    }
}
module engrave_front(t, x) {
    translate([x, OUT[1] + 0.6, TOP_Z + 9.5]) rotate([90, 0, 0]) linear_extrude(1)
        text(t, size = 3.0, halign = "center", valign = "center", font = "Liberation Sans:style=Bold");
}

// ---------------------------------------------------------------- lid
module lid() {
    tongue = ABOVE_PCB - JACK_TOP - 0.3;     // closes the notch tops above the jacks
    difference() {
        union() {
            rbox(OUT[0], OUT[1], OUT[2], OUT[3], LID_T, CORNER_R);
            // lip inside the walls (left out on the right side, over the jacks)
            translate([0, 0, -LIP_H]) difference() {
                rbox(IN_X0 + FIT, IN_Y0 + FIT, IN_X1 - FIT, IN_Y1 - FIT, LIP_H + eps, max(0.5, CORNER_R - WALL));
                rbox(IN_X0 + FIT + 1.4, IN_Y0 + FIT + 1.4, IN_X1 - FIT - 1.4, IN_Y1 - FIT - 1.4, LIP_H + 1, 0.5);
                translate([IN_X1 - 6, IN_Y0 - 1, -1]) cube([10, IN_Y1 - IN_Y0 + 2, LIP_H + 2]);
            }
            translate([IN_X1 - 1 + FIT, IO_Y0 + FIT, -tongue]) cube([WALL + 1 - FIT, IO_Y1 - IO_Y0 - 2 * FIT, tongue + eps]);
        }
        if (FAN) translate([SOC[0], SOC[1], -1]) {
            difference() {                       // grille: open disc minus ribs
                cylinder(r = 13.5, h = LID_T + 2);
                for (r = [5, 9.5]) difference() {
                    cylinder(r = r + 0.9, h = LID_T + 2);
                    translate([0, 0, -1]) cylinder(r = r - 0.9, h = LID_T + 4);
                }
                for (a = [0, 60, 120]) rotate([0, 0, a]) translate([-14, -0.8, 0]) cube([28, 1.6, LID_T + 2]);
            }
            for (x = [-12, 12], y = [-12, 12]) translate([x, y, 0]) cylinder(d = 3.2, h = LID_T + 2);
        }
        if (!FAN) for (i = [0:6]) translate([SOC[0] - 15 + i * 5, SOC[1] - 12, -1]) cube([2, 24, LID_T + 2]);
        if (BUTTON) translate([72, 48, -LIP_H - 1]) cylinder(d = 7.2, h = LID_T + LIP_H + 2);
        if (LABELS) translate([72, 40.5, LID_T - 0.6]) linear_extrude(1)
            text("REC", size = 3.5, halign = "center", valign = "center", font = "Liberation Sans:style=Bold");
    }
}

// ---------------------------------------------------------------- placement
if (PART == "base") base();
else if (PART == "lid") translate([0, 0, LID_T]) rotate([180, 0, 0]) lid();   // print top-down
else if (PART == "both") {
    base();
    translate([0, 2 * OUT[3] + 8, LID_T]) rotate([180, 0, 0]) lid();
}
else if (PART == "assembly") {
    color("lightgray") base();
    color("green", 0.6) translate([0, 0, PCB_Z]) cube([PCB_L, PCB_W, PCB_T]);
    color("steelblue", 0.5) translate([0, 0, BASE_H]) lid();
}
