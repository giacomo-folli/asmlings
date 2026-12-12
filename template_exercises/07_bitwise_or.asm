; EXERCISE 7: Bitwise OR — Setting Bits
; The OR instruction sets bits. If either operand has a 1, the result has a 1.
;
; BX is initialized during test setup (tested with multiple inputs).
; Set bits 4..7 (mask 0x00F0) in BX while leaving all other bits unchanged.
; Example: 0x0F00 -> 0x0FF0.

global _start
section .text
_start:
    ; BX is initialized during test setup.
    ; Write your code here:

    hlt
