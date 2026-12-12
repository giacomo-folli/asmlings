; EXERCISE 28: TEST — Non-Destructive Bit Check
; TEST performs a bitwise AND but ONLY updates FLAGS; it does not store the result.
; It is the read-only counterpart of AND, used to check individual bits.
; If the tested bit is 0 → ZF=1. If non-zero → ZF=0.
;
; AX is initialized during test setup (tested with both odd and even values).
; Use TEST to check bit 0 (the LSB).
; If bit 0 is set, jump to `bit_set` to place 0x0001 in BX.
; If bit 0 is clear, jump to `bit_clear` to place 0x0000 in BX.

global _start
section .text
_start:
    ; AX is initialized during test setup.

    ; Write your code here:
    
bit_set:
    mov bx, 0x0001
    hlt

bit_clear:
    mov bx, 0x0000
    hlt
