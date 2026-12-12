; EXERCISE 17: CMP and Conditional Jump
; CMP subtracts its second operand from the first WITHOUT storing the result.
; It only updates the FLAGS register.
; JE  (Jump if Equal)     jumps when the Zero Flag (ZF) is set.
; JNE (Jump if Not Equal) jumps when ZF is clear.
;
; AX is initialized during test setup (tested with 0x000A and other values).
; Compare AX against 0x000A:
;   - If AX == 0x000A, set BX to 0x0001 (ZF remains 1).
;   - Otherwise, set BX to 0x0002 (ZF remains 0).

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
