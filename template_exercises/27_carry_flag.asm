; EXERCISE 27: The Carry Flag and ADC
; ADD sets the Carry Flag (CF) when the result overflows 16 bits.
; ADC (Add with Carry) adds two operands PLUS the current CF.
; Together, ADD + ADC allow you to add 32-bit numbers stored in two registers.
;
; Two 32-bit numbers are initialized during test setup:
;   A = DX:AX  (high word in DX, low word in AX)
;   B = CX:BX  (high word in CX, low word in BX)
;
; Compute DX:AX = DX:AX + CX:BX using ADD for the low word and ADC for the high word.
; Note: the test suite also checks the final Carry Flag (CF) on 32-bit overflow.

global _start
section .text
_start:
    ; DX:AX and CX:BX are initialized during test setup.
    ; Write your code here:

    hlt
