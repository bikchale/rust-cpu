#include "screen.c"
#define OUT0 8
#define OUT1 9
#define IN0 0
#define IN1 1


int main() {
  int player_y = 0;
  VRAM[player_y] = WHITE << 12;
  VRAM[player_y + 8] = WHITE << 12;
  VRAM[player_y + 16] = WHITE << 12;
  VRAM[player_y + 24] = WHITE << 12;

  while (1) {
    if (*IN0 == 1) {
      VRAM[player_y + 24] = BLACK << 12;
      player_y = player_y - 8;
      VRAM[player_y] = WHITE << 12;

      *IN0 = 0;
    } else if (*IN0 == 3) {
      VRAM[player_y] = BLACK << 12;
      player_y = player_y + 8;
      VRAM[player_y + 24] = WHITE << 12;
      *IN0 = 0;
    }

    *OUT0 = *(&player_y + 0);
    *OUT1 = *IN0;
  }
}
