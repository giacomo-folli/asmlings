; EXERCISE 12: Shift Right — Divide by Powers of Two
; SHR (Shift Right) shifts bits toward the LSB, filling with zeros on the left.
; Each right shift by 1 is equivalent to an unsigned division by 2.
;
; BX is initialized during test setup (tested with multiple inputs).
; Shift BX right by 3 bits.
; Example: 0x0080 -> 0x0010.

global _start
section .text
_start:
    ; BX is initialized during test setup.
    ; Write your code here:

    hlt
