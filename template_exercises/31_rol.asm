; EXERCISE 31: ROL — Rotate Left
; ROL rotates bits left: the MSB that falls off the top wraps around to the LSB.
; Unlike SHL, no bits are lost — they cycle around.
;
; AX is initialized during test setup (tested with multiple inputs).
; Rotate AX left by 1 bit.
; Example: 0x8001 (1000 0000 0000 0001) -> 0x0003 (0000 0000 0000 0011).

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
