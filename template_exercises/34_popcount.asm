; EXERCISE 34: Count the Set Bits — Popcount (Third Long Program)
; Count how many bits are 1 in the 16-bit value in AX and store the count in BX.
; This operation is known as "population count" or "popcount".
;
; AX is initialized during test setup (tested with multiple values, including
; 0xA5F3 -> 10, 0x0000 -> 0, and 0xFFFF -> 16).
;
; Suggested algorithm (shift-and-test):
;   • Use CX = 16 as the loop counter (one iteration per bit).
;   • Each iteration: use SHR (or ROR) on AX to shift a bit into the Carry Flag.
;     With SHR, bit 0 shifts into CF, so use:
;         shr ax, 1
;         adc bx, 0    ; adds CF to BX — clever one-liner!
;   • Repeat 16 times with LOOP.
;
; Alternative: use TEST + JZ to check bit 0 each round, then SHR by 1.

global _start
section .text
_start:
    ; AX is initialized during test setup.
    xor bx, bx          ; BX = 0  (bit counter)
    mov cx, 16          ; 16 bits to process

    ; Write your loop here:

    hlt
