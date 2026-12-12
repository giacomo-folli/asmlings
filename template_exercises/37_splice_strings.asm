; EXERCISE 37: Splice Strings
;
; You have two null-terminated C strings in memory:
;
;     s1: "hello world!"
;     s2: "goodnight"
;
; Construct a third string `s3` containing, in this order:
;
;   1. The first half of `s1` (read forward)
;   2. The second half of `s2`, written IN REVERSE
;
; "Half" of a string of length L means the first L/2 characters (integer division,
; rounded down) and the remaining L - (L/2) characters as the second half.
;
; Example with the default data above:
;   s1 = "hello world!" (12 chars) -> first half (6)  = "hello "
;   s2 = "goodnight"    (9 chars)  -> second half (5) = "night"
;        written in reverse        = "thgin"
;
;   resulting s3 = "hello thgin"
;
; Constraints:
;   - Compute string lengths with a dedicated `str_len` function (scan until '\0').
;   - Perform the copy into `s3` in a function called `splice_strings`, passing
;     the addresses of `s1`, `s2`, and `s3` via the STACK.
;   - `s3` must be null-terminated ('\0') at the end.
;   - The test harness runs multiple test cases with different `s1` and `s2` strings.
;
; Press 'h' in watch mode if you get stuck.

global _start
section .text

_start:
    hlt

splice_strings:
    ; TODO: implement the logic to splice s1 and s2 into s3.
    ; Call `str_len` from here to get string lengths.


str_len:
    ; TODO: implement null-terminated string length calculation.


section .data
    s1: db "hello world!", 0
        times 20 db 0
    s2: db "goodnight", 0
        times 20 db 0
    s3: times 64 db 0
