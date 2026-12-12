; EXERCISE 9: Shift Left — Multiply by Powers of Two
; SHL (Shift Left) shifts bits to the left, filling with zeros on the right.
; Each left shift by 1 is equivalent to multiplying by 2.
;
; AX is initialized during test setup (tested with multiple inputs).
; Shift AX left by 4 bits.
; Example: 0x0003 -> 0x0030.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
