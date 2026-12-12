; EXERCISE 6: Bitwise AND — Masking
; The AND instruction performs a bitwise AND.
; It is commonly used to MASK (isolate) specific bits.
;
; AX is initialized during test setup (tested with multiple inputs).
; Mask AX to keep only its low byte (bits 0..7).
; Example: 0xABCD -> 0x00CD.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    ; Write your code here:

    hlt
