; @ - references register
; & - references memory address
; $ - references variable
; 0x - references hexadecimal number
; TODO:
; - add .vars support
; - use extra 2 instructions for either stack or no
;.vars
;out 0x8
;.end

.org 16
SET @A 1
SET @B 1
SET @C 2
SET @L 46368

SET @A @B
SET @B @C
SUM @C @A @B
STR 8 @C
JLT 24 @C @L
HLT
