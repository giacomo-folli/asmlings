; EXERCISE 14: Unsigned Multiply (MUL)
; MUL multiplies AX by the given operand.
; For a 16-bit operand:  DX:AX = AX * operand
; (the 32-bit result is split across DX (high word) and AX (low word)).
;
; AX and BX are initialized during test setup (including a 32-bit case where DX != 0).
; Multiply AX by BX so DX:AX holds the full 32-bit product.

global _start
section .text
_start:
    ; AX and BX are initialized during test setup.
    ; Write your code here:

    hlt
