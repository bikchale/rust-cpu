.org 16
LDR @A 0    ; gets keyboard input
SET @L 10   ; 'x' key
STR 8 @A    ; stores input into 8
JIQ 32 @A @L; halts program if 'x' pressed
STR 0 @Z
SET @PC 16

.org 32
HLT
