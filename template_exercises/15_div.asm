; EXERCISE 15: Unsigned Divide (DIV)
; DIV divides the 32-bit value DX:AX by the given operand.
; After division: AX = quotient, DX = remainder.
;
; AX (dividend) and BX (divisor) are initialized during test setup,
; and DX starts with leftover non-zero data!
; Zero out DX first, then divide AX by BX so AX = quotient and DX = remainder.

global _start
section .text
_start:
    ; AX and BX are initialized during test setup (DX starts non-zero!).
    ; Write your code here:

    hlt
