; EXERCISE 35: Merge Vectors
;
; You have two arrays of 16-bit signed integers with the same number of elements:
;     vec1: 5, -2, 9, 0, -7, 3
;     vec2: 1, 4, -3, 8, 2, -6
;
; Write a program that produces a third array, vec3, by iterating
; over vec1 from left to right and vec2 from right to left
; AT THE SAME TIME, alternating sum and difference between the corresponding elements:
;
;   vec3[0] = vec1[0] + vec2[last]
;   vec3[1] = vec1[1] - vec2[second_to_last]
;   vec3[2] = vec1[2] + vec2[...]
;   ... and so on, alternating + and -.
;
; Once vec3 is calculated, sum ALL its negative elements
; (ignore positive or zero ones) and store that total in the AX register.
;
; Constraints:
;   - The calculation of vec3 must happen in a separate function
;     (call it what you want), invoked with `call` from _start.
;   - The addresses of the three arrays and the number of elements N (`[vec_len]`)
;     must be passed to the function ON THE STACK (push before the call), not via registers.
;   - The solution must work for any N (the test harness runs multiple lengths).
;
; With the default data above, the correct result in AX is -8 (0xFFF8 in 16-bit hex).
; Press 'h' in watch mode if you get stuck.

global _start
section .text

_start:
    ; TODO: prepare parameters on the stack and call the function
    ; that fills vec3, then calculate the sum of negative numbers and put it in AX.

    hlt

section .data
    vec1:    dw 5, -2, 9, 0, -7, 3
    vec2:    dw 1, 4, -3, 8, 2, -6
    vec_len: dw 6
    vec3:    times 6 dw 0
