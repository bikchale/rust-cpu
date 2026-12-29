## Overview
-   **Word Size:** 16-bit computer
-   **Architecture:** Von Neumann architecture
-   **Memory:** 16-bit word-addressable memory (`65,536` addresses: `0x0000` – `0xFFFF`)
-   **Instruction Length:** 2 addresses (32 bits total per instruction)

## Instructions

### Bit Layout
```text
[OPC: 4 bits][RD: 4 bits][RS1: 4 bits][RS2: 4 bits][OPND: 16 bits]
```
-   **OPC:** Opcode
-   **RD:** Register destination
-   **RS1 / RS2:** Register source (number suffix indicates which source operand)
-   **OPND:** 16-bit immediate operand stored in the second memory word

### Opcodes
Assembly Instruction|Operation
-|-
NOP                  | No operation
SUM \<RD> \<RS1> \<RS2> | RS1 + RS2 -> RD
DIF \<RD> \<RS1> \<RS2> | RS1 - RS2 -> RD
NOT \<RD> \<RS2>       | ~RS2 -> RD
SFT \<RD> \<RS1> \<RS2> | Shifts RS1 based RS2 (0 = L, 1 = R) -> RD
XOR \<RD> \<RS1> \<RS2> | RS1 ^ RS2 -> RD
AND \<RD> \<RS1> \<RS2> | RS1 & RS2 -> RD
OOR \<RD> \<RS1> \<RS2> | RS1 | RS2 -> RD
LDR \<RD> \<RS2>       | Loads value from RAM address in RS2 into RD
STR \<RD> \<RS2>       | Stores value from RS2 into RAM address of RD
JIQ \<RD> \<RS1> \<RS2> | Jumps to address written in RD if RS1 == RS2
JLT \<RD> \<RS1> \<RS2> | Jumps to address written in RD if RS1 < RS2
SET \<RD> \<RS2>       | Sets RD to value of RS2
HLT                  | Halts all operations


----------

## Registers & Data Locations
Index|Register
-|-
0 | Zero Register
1 | Register A
2 | Register B
3 | Register C
4 | Register D
5 | Register E
6 | Register F
7 | Register G
8 | Register H
9 | Register I
A | Register J
B | Register K
C | Register L
D | Stack Pointer
E | Program Counter
F | Instruction Operand

## Memory Allocation
Address|Purpose
-|-
0x0000          | 1 16-bit input (Primary key)
0x0001          | 1 16-bit input (Secondary key)
0x0002 - 0x0007 | \<empty>
0x0008 - 0x000F | 8 16-bit outputs
0x0010 - 0xEFFF | Program code & free space
0xF000 - 0xFDFF | C static data / string literals (3,584 words)
0xFE00 - 0xFEFF | Stack (256 words)
0xFF00 - 0xFFFF | VRAM (16 colour 32x32 display)
## Key Inputs
Hex|Binary|Key
-|-|-
1 | 0001 | W
2 | 0010 | A
3 | 0011 | S
4 | 0100 | D
5 | 0101 | \<UP ARROW>
6 | 0110 | \<DOWN ARROW>
7 | 0111 | \<LEFT ARROW>
8 | 1000 | \<RIGHT ARROW>
9 | 1001 | Z
A | 1010 | X
## VRAM Information

### Addressing & Pixel Drawing

-   **Memory Layout:** Each 16-bit word holds 4 pixels (4 bits per pixel).
    -   `0xFF00` -> Top-left-most 4 pixels
    -   `0xFF01` -> Next 4 pixels to the right
-   **Bit Order:** `MSB -> left-most pixel`, `LSB -> right-most pixel`

### Colour Palette
Hex ID|Binary ID|Colour Code
-|-|-
0 | 0000 | #000000
1 | 0001 | #1D2B53
2 | 0010 | #7E2553
3 | 0011 | #008751
4 | 0100 | #AB5236
5 | 0101 | #5F574F
6 | 0110 | #C2C3C7
7 | 0111 | #FFF1E8
8 | 1000 | #FF004D
9 | 1001 | #FFA300
A | 1010 | #FFEC27
B | 1011 | #00E436
C | 1100 | #29ADFF
D | 1101 | #83769C
E | 1110 | #FF77A8
F | 1111 | #FFCCAA


# Mini-C

### Supported Actions

-  Functions (`main` entry point)
-   Variable & Stack Array Declarations (`int x = 1;`, `int arr[4];`)
-   Expressions (arithmetic, bitwise, logical, comparisons, assignments)
-   Pointers & Indexing (`*ptr`, `&var`, `arr[i]`, `ptr[i]`)
-   String & Character Literals (`"Hello"`, `'A'`, `'\0'`)
-   If / Else Statements
-   While & For Loops
-   Block Statements
-   Return

### Supported Types

Name|Description
-|-
**`int`**| 16-bit unsigned integer
**`int*`**|Pointer to a 16-bit memory address (supports MMIO addresses like `0xFF00`)
**`char`**|16-bit character code point
**`char*`**|Pointer to a 16-bit character or null-terminated string
**`T[N]`**|Fixed-size stack-allocated array of `N` words (decays to `T*` in expressions and function calls)

### Operators
Category|Operators|Notes
-|-|-
**Arithmetic**|`+`, `-`, `*`|`/` and `%` are not yet implemented; `*` uses software shift-and-add
**Bitwise**|`&`, `|`, `^`, `~`, `<<`, `>>`|Shifts map to single-bit `SFT` instructions
**Logical**|`&&`, `||`, `!`|Evaluates to `1` (true) or `0` (false)
**Comparison**|`==`, `!=`, `<`, `>`|`<=` and `>=` are not yet implemented
**Pointer & Memory**|`&` (address-of), `*` (dereference), `[]` (index)|Offsets scale by 1 word (16 bits)
**Assignment**|`=`|Supports variables, `*ptr`, and `arr[i]`

### Memory & Calling Notes
-   **Word Addressing:** All types and pointer offsets are measured in **16-bit words** (e.g., `ptr + 1` advances by 1 address, not 1 byte).
-   **String Literals:** Null-terminated 16-bit strings are stored in static RAM starting at `0xF000`.
-   **MMIO Access:** Raw integer addresses can be assigned directly to pointers (e.g., `int* vram = 0xFF00; *vram = 0x1234;`).
-   **Calling Convention:** Arguments are pushed left-to-right onto the stack (`@SP`), the frame pointer is saved in `@L`, and return values are placed in `@A`
