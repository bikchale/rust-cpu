.org 16
SET @L 10

loop:
  LDR @A 0
  LDR @B 1
  STR 8 @A
  STR 9 @B
  JIQ quit @A @L
  STR 0 @Z
  STR 1 @Z
  SET @PC loop

quit: HLT
