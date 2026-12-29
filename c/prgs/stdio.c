#define VRAM 65280

// colours
#define BLACK 0
#define DARKBLUE 1
#define MAROON 2
#define DARKGREEN 3
#define BROWN 4
#define DARKGREY 5
#define LIGHTGREY 6
#define WHITE 7
#define RED 8
#define ORANGE 9
#define YELLOW 10
#define GREEN 11
#define BLUE 12
#define GREY 13
#define PINK 14
#define PEACH 15

// input/output addresses
#define IN0 0
#define IN1 1
#define OUT0 0x8
#define OUT1 0x9
#define OUT2 0xA
#define OUT3 0xB
#define OUT4 0xC
#define OUT5 0xD
#define OUT6 0xE
#define OUT7 0xF

// KEYS KEYS KEYS O Algo!
#define KEY_W 1
#define KEY_A 2
#define KEY_S 3
#define KEY_D 4
#define KEY_UP
#define KEY_DOWN
#define KEY_LEFT
#define KEY_RIGHT
#define KEY_Z
#define KEY_X

void drawPixel(int x, int y, int colour) {
  // Word index: y * 8 + (x / 4)
  int idx = (y << 3) + (x >> 2);
  // Bit shift inside the 16-bit word: (3 - (x % 4)) * 4
  int shift = (3 - (x & 3)) << 2;

  int mask = ~(15 << shift);
  VRAM[idx] = (VRAM[idx] & mask) | ((colour & 15) << shift);
}

void clearScreen(int colour) {
  int packed = (colour << 12) + (colour << 8) + (colour << 4) + colour;
  for (int i = 0; i < 256; i = i + 1) {
    VRAM[i] = packed;
  }
}
