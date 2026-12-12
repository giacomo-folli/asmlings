; EXERCISE 30: Signed Comparisons — JL and JG
; JL (Jump if Less)    uses the Sign and Overflow flags for SIGNED comparison.
; JG (Jump if Greater) is the signed equivalent of JA.
; Compare with JB/JA which are unsigned (Carry-based).
;
; AX is initialized during test setup (tested with negative and positive values).
; Compare AX to 0x0000 using a signed comparison.
; If AX < 0 (signed), jump to `is_negative` to set BX = 0xFFFF.
; Otherwise jump to `is_positive` to set BX = 0x0001.

global _start
section .text
_start:
    ; AX is initialized during test setup.

    ; Write your code here:
    
is_negative:
    mov bx, 0xFFFF
    hlt

is_positive:
    mov bx, 0x0001
    hlt
