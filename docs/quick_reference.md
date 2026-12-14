# 8086 Quick Reference and Exercise Index

ASMLings teaches assembly with NASM-style syntax and a 16-bit x86 emulator. The templates show the instruction subset used by the exercises; this short guide is not a complete reference for every x86 processor.

## Registers and operands

The main 16-bit registers are `AX`, `BX`, `CX`, and `DX`. Their low and high bytes can be addressed separately: `AX` is `AH:AL`, `BX` is `BH:BL`, `CX` is `CH:CL`, and `DX` is `DH:DL`. The index and pointer registers used in later exercises include `SI`, `DI`, `BP`, and `SP`.

NASM writes the destination first. A number without a prefix is decimal; use `0x` for hexadecimal values, as the templates do.

```nasm
mov ax, 0x1234      ; put a value in AX
mov bx, ax          ; copy AX into BX
mov al, 0x7F        ; set the low byte of AX
```

Square brackets mean “read or write memory at this address.” Without brackets, a label can be used as an address:

```nasm
mov bx, value       ; put value's address in BX
mov ax, [value]     ; read the word stored at value
mov [result], ax    ; write AX to result

section .data
value  dw 0x1234
result dw 0
```

`db` reserves byte data; `dw` reserves 16-bit word data. Arrays can be traversed by loading an address into `SI` and advancing it by two bytes for each word.

## Common instructions

| Instruction | What it does |
|---|---|
| `mov dest, src` | Copies a value. It does not add or subtract. |
| `add dest, src` / `sub dest, src` | Adds to or subtracts from the destination. |
| `inc reg` / `dec reg` | Adds or subtracts one. |
| `and`, `or`, `xor` | Combines bits. `and` can keep selected bits; `or` can set them; `xor reg, reg` clears a register. |
| `not reg` / `neg reg` | Flips every bit / computes the two's-complement negation. |
| `shl reg, n` / `shr reg, n` | Shifts bits left / right, filling the open bits with zeroes. |
| `cmp left, right` | Sets comparison flags as if it subtracted, without storing the result. |
| `test left, right` | Sets flags from a bitwise AND without storing the result. |
| `jmp label` / `je label` / `jne label` | Jumps always / when equal / when not equal. `jz` and `jnz` are aliases for `je` and `jne`. |
| `push reg` / `pop reg` | Saves a word on the stack / restores the most recently saved word. |
| `call label` / `ret` | Calls a subroutine / returns to the instruction after the call. |
| `loop label` | Decrements `CX` and jumps while `CX` is not zero. |

## Flags and comparisons

Arithmetic and comparison instructions update flags such as the Carry Flag (`CF`), Zero Flag (`ZF`), Sign Flag (`SF`), and Overflow Flag (`OF`). Conditional jumps read those flags, so put the jump immediately after the instruction whose result you want to check.

```nasm
cmp ax, 0x000A
je equal            ; jump when AX equals 10
jne not_equal       ; jump when AX is different
```

Use signed jumps such as `jl` and `jg` for signed values. Use unsigned jumps such as `jb` and `ja` for non-negative bit patterns. They interpret the same register bits differently.

## Words, multiplication, and division

For 16-bit unsigned multiplication, `mul bx` multiplies `AX` by `BX` and stores the 32-bit result in `DX:AX` (`DX` is the high word, `AX` the low word). For division, `div bx` divides `DX:AX` by `BX`; the quotient goes to `AX` and the remainder to `DX`. Clear `DX` first when the intended dividend is only the value in `AX`.

## Stack and subroutines

The stack is last-in, first-out. A 16-bit `push` reserves a word and a matching `pop` restores it. `call` also saves a return address on the stack; `ret` uses it to resume the caller. Keep pushes and pops balanced.

## Exercise index

| # | Exercise | Main topics |
|---:|---|---|
| 1 | [Bare Metal](../template_exercises/01_bare_metal.asm) | Load a register with `mov` |
| 2 | [Register Halves](../template_exercises/02_halves.asm) | High and low bytes |
| 3 | [Addition](../template_exercises/03_addition.asm) | `add` |
| 4 | [Subtraction](../template_exercises/04_subtraction.asm) | `sub` |
| 5 | [Register to Register](../template_exercises/05_reg_to_reg.asm) | Copy between registers |
| 6 | [Bitwise AND](../template_exercises/06_bitwise_and.asm) | Masking bits |
| 7 | [Bitwise OR](../template_exercises/07_bitwise_or.asm) | Setting bits |
| 8 | [XOR](../template_exercises/08_xor.asm) | Clearing registers |
| 9 | [Shift Left](../template_exercises/09_shift_left.asm) | Shifting and powers of two |
| 10 | [The Stack](../template_exercises/10_stack.asm) | `push` and `pop` |
| 11 | [Bitwise NOT](../template_exercises/11_bitwise_not.asm) | Flipping bits |
| 12 | [Shift Right](../template_exercises/12_shift_right.asm) | Unsigned right shift |
| 13 | [INC and DEC](../template_exercises/13_inc_dec.asm) | Increment and decrement |
| 14 | [Unsigned Multiply](../template_exercises/14_mul.asm) | `mul` and `DX:AX` |
| 15 | [Unsigned Divide](../template_exercises/15_div.asm) | `div`, quotient, and remainder |
| 16 | [NEG](../template_exercises/16_neg.asm) | Two's-complement negation |
| 17 | [CMP and Conditional Jump](../template_exercises/17_cmp.asm) | Compare and branch |
| 18 | [Unconditional Jumps](../template_exercises/18_jmp.asm) | `jmp` and labels |
| 19 | [Jump if Zero](../template_exercises/19_jz.asm) | `jz` and `ZF` |
| 20 | [The LOOP Instruction](../template_exercises/20_loop.asm) | Counted loops with `CX` |
| 21 | [Reading From Memory](../template_exercises/21_read_mem.asm) | Read a word by label |
| 22 | [Writing To Memory](../template_exercises/22_write_mem.asm) | Store a word by label |
| 23 | [Register-Indirect Addressing](../template_exercises/23_reg_ind_address.asm) | Pointers and `[bx]` |
| 24 | [Array Traversal with SI](../template_exercises/24_source_index.asm) | Walk through an array |
| 25 | [CALL and RET](../template_exercises/25_subroutines.asm) | Subroutines |
| 26 | [XCHG](../template_exercises/26_xchg.asm) | Swap registers |
| 27 | [The Carry Flag and ADC](../template_exercises/27_carry_flag.asm) | Add two 32-bit values |
| 28 | [TEST](../template_exercises/28_bit_check.asm) | Check bits through flags |
| 29 | [PUSHA and POPA](../template_exercises/29_pusha_popa.asm) | Save and restore registers |
| 30 | [Signed Comparisons](../template_exercises/30_sign_comp.asm) | Signed conditional jumps |
| 31 | [ROL](../template_exercises/31_rol.asm) | Rotate bits left |
| 32 | [Absolute Value](../template_exercises/32_abs_val.asm) | Branching and signed values |
| 33 | [Find the Maximum](../template_exercises/33_max.asm) | Array scan and unsigned comparison |
| 34 | [Popcount](../template_exercises/34_popcount.asm) | Count set bits |
| 35 | [Merge Vectors](../template_exercises/35_merge_vectors.asm) | Two arrays and alternating arithmetic |
| 36 | [Redact String](../template_exercises/36_redact_string.asm) | Strings, indices, and bounds |
| 37 | [Splice Strings](../template_exercises/37_splice_strings.asm) | String traversal and copying |
