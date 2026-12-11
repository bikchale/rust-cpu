.org 16
LDR @A 0    ; gets keyboard input
SET @L 113  ; ascii value for 'q'
STR 8 @A    ; stores input into 8
JIQ 30 @A @L; halts program if 'q' pressed
JLT 32 @Z @A
STR 0 @Z
SET @PC 16

HLT

STR 9 @A    ; stores input into 9
STR 0 @Z    ; sets input to 0
SET @PC 16
