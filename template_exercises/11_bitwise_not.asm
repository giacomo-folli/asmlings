; EXERCISE 11: Bitwise NOT — Flipping Bits
; The NOT instruction flips every bit of a value (bitwise complement).
; On a 16-bit register, NOT AX means AX = ~AX.
;
; AX is initialized during test setup (tested with multiple inputs).
; Apply NOT to AX.
; Example: 0x00FF -> 0xFF00.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
