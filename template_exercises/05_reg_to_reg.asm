; EXERCISE 5: Register to Register
; AX is initialized during test setup (tested with multiple inputs).
; Copy AX into DX without modifying AX.
; Example: if AX starts as 0xBEEF, both AX and DX should equal 0xBEEF.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
