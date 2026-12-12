; EXERCISE 36: Redact String
;
; The program must:
;
;   1. Process a null-terminated string (`input_str`) defined in memory.
;
;   2. Use an array of byte positions (`indices`, length `[num_indices]`) to "redact":
;
;        indices: 1, 4, 4, 9, 50
;
;      Each number is a 0-based position in the ORIGINAL string.
;      Characters at those positions must be omitted from the final output.
;
;   3. IMPORTANT: indices always refer to the original string, not the modified one.
;      A duplicate index must not cause errors, and an out-of-bounds index must
;      simply be ignored.
;
;   4. Write the resulting string into `out_buf` in memory, terminated by '\0'.
;
; Example: for "Hello world!" with indices 1, 4, 4, 9, 50:
;      (H=0 e=1 l=2 l=3 o=4 ' '=5 w=6 o=7 r=8 l=9 d=10 !=11)
;      the result in `out_buf` must be:
;
;      Hll word!
;
; Constraints:
;   - Scan the original string ONCE, copying only kept characters into `out_buf`.
;   - Put this logic in a function called with `call`, passing parameters via the
;     stack: address of `input_str`, address of `indices`, `[num_indices]`, and
;     address of `out_buf`.
;   - The test harness runs multiple test cases with different inputs and counts.
;
; Press 'h' in watch mode if you get stuck.

global _start
section .text

_start:
    ; TODO: prepare parameters on the stack and call the function
    ; that processes input_str and produces out_buf.

    hlt

section .data
    input_str:   db "Hello world!", 0
    indices:     db 1, 4, 4, 9, 50
    num_indices: dw 5
    out_buf:     times 256 db 0
