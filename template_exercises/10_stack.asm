; EXERCISE 10: The Stack — PUSH and POP
; The stack is a region of memory that works Last-In, First-Out (LIFO).
; PUSH decrements SP by 2 and writes a word to [SS:SP].
; POP  reads a word from [SS:SP] and increments SP by 2.
;
; AX is initialized during test setup (tested with multiple inputs).
; Push AX onto the stack, then pop it into BX.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
