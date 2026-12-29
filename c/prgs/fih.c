#include "screen.c"

int main() {
  VRAM[8] = ORANGE + (ORANGE << 4);
  VRAM[9] = (ORANGE << 12) + (ORANGE << 8) + (ORANGE << 4);
  VRAM[10] = (ORANGE << 12) + (ORANGE << 8);
  VRAM[16] = (ORANGE << 8) + ORANGE;
  VRAM[17] = (ORANGE << 12) + (ORANGE << 8) + (ORANGE << 4) + ORANGE;
  VRAM[18] = (ORANGE << 12) + (WHITE << 8);
  VRAM[24] = (WHITE << 8) + (WHITE << 4) + WHITE;
  VRAM[25] = (WHITE << 12) + (WHITE << 8) + (ORANGE << 4) + ORANGE;
  VRAM[26] = (ORANGE << 12) + (WHITE << 8);
  VRAM[32] = (WHITE << 4) + WHITE;
  VRAM[33] = (WHITE << 12) + (WHITE << 8) + (ORANGE << 4);
  VRAM[34] = (ORANGE << 12) + (ORANGE << 8);

  while (1) {}
}
