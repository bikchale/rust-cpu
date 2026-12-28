#define VRAM 65280

int main() {
    int *vram = VRAM;

    // Row 1 (offset 8 = 65288)
    vram[8]  = 1799; // . # . #
    vram[9]  = 1911; // . # # #

    // Row 2 (offset 16 = 65296)
    vram[16] = 1799; // . # . #
    vram[17] = 112;  // . . # .

    // Row 3 (offset 24 = 65304)
    vram[24] = 1911; // . # # #
    vram[25] = 112;  // . . # .

    // Row 4 (offset 32 = 65312)
    vram[32] = 1799; // . # . #
    vram[33] = 112;  // . . # .

    // Row 5 (offset 40 = 65320)
    vram[40] = 1799; // . # . #
    vram[41] = 1911; // . # # #

    // Keep the screen on
    while (1) {
    }

    return 0;
}

