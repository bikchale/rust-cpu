.org 16
SET @A 0 ; counter
SET @B 50 ; maximum count length

loop:
  SUM @A @A 1 ; increments @A
  STR 8 @A ; outputs value of @A
  JLT loop @A @B ; loops

HLT
