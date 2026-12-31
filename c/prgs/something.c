int main() {
  int x = 0;
  x = 2;

  if (x < 1) {
    return 1;
  } else if (x > 2) {
    return 2;
  }

  while (x < 5) {
    x = x + 1;
    if (x > 3) {
      break;
    } else {
      continue;
    }
  }

  return x;
}
