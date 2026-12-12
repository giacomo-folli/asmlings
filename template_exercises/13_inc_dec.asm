; EXERCISE 13: INC and DEC
; INC adds 1 to a register. DEC subtracts 1.
; They are shorter encodings than "add ax, 1" or "sub ax, 1".
;
; AX is initialized during test setup (tested with multiple inputs).
; Increment AX three times, then decrement it once (net +2).
; Example: 0x000A -> 0x000C.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
