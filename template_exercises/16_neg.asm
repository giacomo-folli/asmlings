; EXERCISE 16: NEG — Two's Complement Negation
; NEG computes the two's complement negation: effectively does (0 - operand).
; It is the signed equivalent of "multiply by -1".
;
; AX is initialized during test setup (tested with both positive and negative inputs).
; Negate AX in place.
; Example: 0x0005 -> 0xFFFB (-5 in 16-bit two's complement).

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
