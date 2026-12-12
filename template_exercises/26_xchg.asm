; EXERCISE 26: XCHG — Swap Without a Temporary
; XCHG swaps the contents of two registers atomically.
; It is equivalent to a three-instruction swap but fits in a single opcode.
;
; AX and BX are initialized during test setup (tested with multiple pairs).
; Use XCHG to swap AX and BX.

global _start
section .text
_start:
    ; AX and BX are initialized during test setup.
    ; Write your code here:

    hlt
