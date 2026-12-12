; EXERCISE 32: Absolute Value (First Long Program)
; Write a short program that computes the absolute value of a signed 16-bit
; number stored in AX.
;
; Strategy (two's complement absolute value):
;   1. Check if AX is negative (MSB set, or compare < 0).
;   2. If negative: negate AX with NEG.
;   3. If non-negative: leave AX unchanged.
;
; The test harness invokes `abs_val` directly with multiple signed inputs
; (negative, positive, and zero). After returning, AX must hold |AX|.
;
; Examples:
;   AX = 0xFFF6 (-10 signed) → result 0x000A
;   AX = 0x0007 (+7  signed) → result 0x0007
;   AX = 0x0000 ( 0  signed) → result 0x0000

global _start
section .text
_start:
    mov ax, 0xFFF6      ; -10 in two's complement
    call abs_val
    hlt

; -----------------------------------------------
; abs_val: compute |AX|, result in AX
; Clobbers: FLAGS only
; -----------------------------------------------
abs_val:
    ; Write your code here:
    ; Hint: compare AX to 0, then conditionally NEG it.
    

    ret
