#define MULTIPLIER 10
#define TOTAL (MULTIPLIER * \
2)

#include "something.c"

int main() {
    int a = TOTAL;
    return add_offset(a) + OFFSET;
}

