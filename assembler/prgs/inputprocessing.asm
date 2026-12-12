.org 16
LDR @A 0    ; gets keyboard input
LDR @B 1    ; rollover
SET @L 10   ; 'x' key
STR 8 @A    ; stores input into 8
STR 9 @B
JIQ 36 @A @L; halts program if 'x' pressed
STR 0 @Z
STR 1 @Z
SET @PC 16

.org 36
HLT
