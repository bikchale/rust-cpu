# Rust CPU
A custom 16-bit Von Neumann computer architecture, assembler, and emulator written in Rust—complete with memory-mapped I/O and a 32×32 PICO-8 color display.

## Highlights

-   **16-bit Word-Addressable Memory:** 64K address space (`0x0000` – `0xFFFF`) with 2-word (32-bit) fixed-length instructions.
-   **Unified Register File:** 12 general-purpose registers (`A`–`L`) alongside memory/control registers (`Zero`, `SP`, `PC`, and `OPND`) mapped directly into the 4-bit register space.
-   **Built-in Graphics & Input:** Memory-mapped keyboard input (`0x0000`–`0x0001`) and a 16-color, 32×32 VRAM buffer (`0xFF00`–`0xFFFF`).
-   **Custom Toolchain:** Includes:
	- Cycle-accurate emulator
	- Label-resolving assembler
	- Basic C compiler

## Quick Start

### Build & Run (Recommended for maximum control)

```bash
# Compile a program
cd c
cargo run --release path/to/program.c > ../assembler/path/to/program.asm
# Assemble the program
cd ../assembler
# make some changes...
cargo run --release path/to/program.asm > path/to/binary.bin
# Run the program
cd ../emulator
echo 'run path/to/binary.bin' | cargo run --release
```
### Quick Test (Recommended for speedy debug testing)
```bash
cd c
./run.sh path/to/program.c
```

## More Information
Please check out [SPEC.md](./SPEC.md) for a more in-depth handbook on how to write & run your own code.

If you would like to see examples of some code, check out:
- `c/prgs` for C
- `assembler/prgs` for assembly
- `emulator/prgs` for machine code (DEPRECATED)
