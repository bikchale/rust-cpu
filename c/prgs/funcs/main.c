#define VRAM 65280

int draw() {
  VRAM[0] = 61440;
  return;
}

int main() {
  draw();
  while (1) {}
}
