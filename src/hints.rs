/// Returns progressive, 3-tier hints for an exercise (nudge → approach → worked example).
pub fn get_hints(exercise_name: &str) -> Option<&'static [&'static str]> {
    match exercise_name {
        "01_bare_metal" => Some(&[
            "Use the `mov` instruction to copy an immediate constant into a 16-bit register.",
            "In Intel/NASM syntax, the destination comes first: `mov <dest>, <src>`. Put `0x1337` into `ax`.",
            "Example:\n  mov ax, 0x1337",
        ]),
        "02_halves" => Some(&[
            "The 16-bit register `AX` is split into an upper byte (`AH`) and a lower byte (`AL`).",
            "Load the high byte (`0xAB`) into `ah` and the low byte (`0xCD`) into `al` using `mov`.",
            "Example:\n  mov ah, 0xAB\n  mov al, 0xCD",
        ]),
        "03_addition" => Some(&[
            "`BX` already holds the starting value from test setup—use `add` to increase it.",
            "Use `add <dest>, <src>` to add the immediate `0x0005` directly into `bx`.",
            "Example:\n  add bx, 0x0005",
        ]),
        "04_subtraction" => Some(&[
            "`CX` already holds the starting value from test setup—use `sub` to decrease it.",
            "Use `sub <dest>, <src>` to subtract `0x000F` from `cx`.",
            "Example:\n  sub cx, 0x000F",
        ]),
        "05_reg_to_reg" => Some(&[
            "`AX` is pre-loaded by the test harness; copy its value into `DX` without modifying `AX`.",
            "Remember Intel operand order: `mov <destination>, <source>` copies from the right operand to the left.",
            "Example:\n  mov dx, ax",
        ]),
        "06_bitwise_and" => Some(&[
            "Use bitwise `and` with a mask to zero out the high byte of `AX` while preserving the low byte.",
            "A 1 bit in the mask keeps the original bit, and a 0 bit clears it. Mask `ax` with `0x00FF`.",
            "Example:\n  and ax, 0x00FF",
        ]),
        "07_bitwise_or" => Some(&[
            "Use bitwise `or` with a bitmask to force specific bits in `BX` to 1 without clearing existing bits.",
            "Bits 4..7 correspond to the mask `0x00F0`. Bitwise OR `bx` with `0x00F0`.",
            "Example:\n  or bx, 0x00F0",
        ]),
        "08_xor" => Some(&[
            "Any bit XORed with itself is 0, so `xor reg, reg` zeroes a register without using `mov`.",
            "Apply `xor` to `cx` with itself and `dx` with itself.",
            "Example:\n  xor cx, cx\n  xor dx, dx",
        ]),
        "09_shift_left" => Some(&[
            "Use `shl` (Shift Left) to shift bits toward the MSB, filling vacated low bits with 0.",
            "Shift `ax` left by 4 bits (equivalent to multiplying by 16): `shl <reg>, <count>`.",
            "Example:\n  shl ax, 4",
        ]),
        "10_stack" => Some(&[
            "Use `push` and `pop` to transfer `AX` into `BX` through the stack (LIFO).",
            "Push `ax` onto the stack first, then pop the top word off the stack into `bx`.",
            "Example:\n  push ax\n  pop bx",
        ]),
        "11_bitwise_not" => Some(&[
            "Use the unary `not` instruction to invert every bit of a register (one's complement).",
            "`not` takes a single operand and modifies it in place. Apply it to `ax`.",
            "Example:\n  not ax",
        ]),
        "12_shift_right" => Some(&[
            "Use `shr` (unsigned Shift Right) to shift bits toward the LSB, filling high bits with 0.",
            "Shift `bx` right by 3 bits (unsigned division by 8): `shr <reg>, <count>`.",
            "Example:\n  shr bx, 3",
        ]),
        "13_inc_dec" => Some(&[
            "`inc` adds 1 to its operand and `dec` subtracts 1.",
            "Apply `inc ax` three times and `dec ax` once to the starting value in `ax`.",
            "Example:\n  inc ax\n  inc ax\n  inc ax\n  dec ax",
        ]),
        "14_mul" => Some(&[
            "Unsigned 16-bit `mul` takes a single operand and implicitly multiplies it by `AX`.",
            "With `mul bx`, the CPU computes the 32-bit product `AX * BX` and stores the high word in `DX` and low word in `AX`.",
            "Example:\n  mul bx",
        ]),
        "15_div" => Some(&[
            "16-bit `div` divides the 32-bit pair `DX:AX` by its operand—watch out for leftover data in `DX`!",
            "Zero `dx` first (e.g. `xor dx, dx`) so `DX:AX` equals just `AX`, then execute `div bx` (quotient → `AX`, remainder → `DX`).",
            "Example:\n  xor dx, dx\n  div bx",
        ]),
        "16_neg" => Some(&[
            "Use the unary `neg` instruction to compute the two's complement negation (`0 - reg`).",
            "`neg` updates its operand in place—apply it directly to `ax`.",
            "Example:\n  neg ax",
        ]),
        "17_cmp" => Some(&[
            "Use `cmp` to compare `AX` with `0x000A` (which updates `ZF`), then branch with `je` or `jne`.",
            "Compare `ax` to `0x000A`, jump to a label that sets `bx = 1` if equal, or fall through to set `bx = 2` and `jmp` to the end. Avoid instructions that clobber `ZF` afterward.",
            "Example:\n  cmp ax, 0x000A\n  je .is_equal\n  mov bx, 0x0002\n  jmp .done\n.is_equal:\n  mov bx, 0x0001\n.done:",
        ]),
        "18_jmp" => Some(&[
            "Use an unconditional `jmp` to leap over the instruction that overwrites `AX`.",
            "Jump directly to the `.target` label placed right before `hlt`.",
            "Example:\n  jmp .target",
        ]),
        "19_jz" => Some(&[
            "Set the Zero Flag based on `AX` (via `cmp ax, 0` or `test ax, ax`), then jump conditionally with `jz`.",
            "If `ax` is zero, `jz .is_zero` transfers control to `.is_zero`; otherwise execution falls through to `mov bx, 0x0002`.",
            "Example:\n  cmp ax, 0\n  jz .is_zero",
        ]),
        "20_loop" => Some(&[
            "The `loop` instruction decrements `CX` and jumps back to a label while `CX != 0`.",
            "Place a label before `add ax, 3`, then follow it with `loop <label>`. `CX` is already initialized to 4.",
            "Example:\n.add_loop:\n  add ax, 3\n  loop .add_loop",
        ]),
        "21_read_mem" => Some(&[
            "In NASM, a bare label is its memory address; wrap it in `[...]` to dereference the value stored there.",
            "Load the 16-bit word at `my_value` into `ax` using bracketed memory syntax.",
            "Example:\n  mov ax, [my_value]",
        ]),
        "22_write_mem" => Some(&[
            "Compute `7 + 8` in `AX`, then store `AX` into memory using `[result]` as the destination operand.",
            "Load `7` into `ax`, add `8`, and write it back with `mov [result], ax`.",
            "Example:\n  mov ax, 7\n  add ax, 8\n  mov [result], ax",
        ]),
        "23_reg_ind_address" => Some(&[
            "Register-indirect addressing uses a pointer register inside brackets (`[bx]`) to read memory.",
            "First load the address of `treasure` into `bx` (no brackets), then dereference `[bx]` into `ax`.",
            "Example:\n  mov bx, treasure\n  mov ax, [bx]",
        ]),
        "24_source_index" => Some(&[
            "Each `dw` array element is 2 bytes wide, so advance `SI` by 2 after reading each word.",
            "Read `[si]` into `ax`, add `ax` to `bx`, and `add si, 2`—repeat 3 times (or use `cx = 3` with `loop`).",
            "Example:\n  mov cx, 3\n.sum:\n  mov ax, [si]\n  add bx, ax\n  add si, 2\n  loop .sum",
        ]),
        "25_subroutines" => Some(&[
            "Use `call` to invoke a subroutine label; its `ret` instruction will return to the line after `call`.",
            "`AX` is already set to `0x0009`—invoke the `double` label right before `hlt`.",
            "Example:\n  call double",
        ]),
        "26_xchg" => Some(&[
            "`xchg` swaps the contents of two registers in a single instruction without a temporary register.",
            "Use `xchg` with `ax` and `bx` as its two operands.",
            "Example:\n  xchg ax, bx",
        ]),
        "27_carry_flag" => Some(&[
            "Add the low 16-bit words first with `add` (updating `CF`), then add the high words with `adc` to include the carry.",
            "Compute `ax += bx` with `add ax, bx`, then `dx += cx + CF` with `adc dx, cx`.",
            "Example:\n  add ax, bx\n  adc dx, cx",
        ]),
        "28_bit_check" => Some(&[
            "`test` performs a non-destructive bitwise AND and sets `ZF = 0` if any masked bit is 1, or `ZF = 1` if all are 0.",
            "Run `test ax, 1`, jump to `bit_set` with `jnz` if bit 0 is set, and otherwise `jmp bit_clear`.",
            "Example:\n  test ax, 1\n  jnz bit_set\n  jmp bit_clear",
        ]),
        "29_pusha_popa" => Some(&[
            "`pusha` already saved all general-purpose registers on the stack before `call clobber`.",
            "Use the matching instruction that pops all general-purpose registers back off the stack.",
            "Example:\n  popa",
        ]),
        "30_sign_comp" => Some(&[
            "For signed integers, use `jl`/`jge` (which inspect `SF` and `OF`) instead of unsigned `jb`/`jae`.",
            "Compare `ax` with `0` (`cmp ax, 0`), jump to `is_negative` using `jl`, and otherwise `jmp is_positive`.",
            "Example:\n  cmp ax, 0\n  jl is_negative\n  jmp is_positive",
        ]),
        "31_rol" => Some(&[
            "`rol` (Rotate Left) shifts bits left and wraps the MSB back around into the LSB.",
            "Rotate `ax` left by 1 bit: `rol <reg>, <count>`.",
            "Example:\n  rol ax, 1",
        ]),
        "32_abs_val" => Some(&[
            "Inside `abs_val`, check whether signed `AX` is negative; only negate it when `< 0`.",
            "Compare `ax` to `0` (`cmp ax, 0`), skip negation with `jge .done` if non-negative, otherwise run `neg ax` before `ret`.",
            "Example:\n  cmp ax, 0\n  jge .done\n  neg ax\n.done:",
        ]),
        "33_max" => Some(&[
            "Walk the 5-word array with `SI` (`add si, 2`) and `CX` (`loop`), updating `AX` whenever `[si]` is larger.",
            "Compare `ax` against `[si]` using unsigned jumps (`cmp ax, [si]` + `jae .skip`, then `mov ax, [si]`), advance `si` by 2, and `loop`.",
            "Example:\n.max_loop:\n  cmp ax, [si]\n  jae .skip\n  mov ax, [si]\n.skip:\n  add si, 2\n  loop .max_loop",
        ]),
        "34_popcount" => Some(&[
            "Shift one bit out of `AX` into the Carry Flag (`CF`) on each of 16 iterations and accumulate `CF` into `BX`.",
            "Loop 16 times (`cx = 16`): `shr ax, 1` puts bit 0 into `CF`, and `adc bx, 0` adds `CF` directly to `bx` with no branch.",
            "Example:\n.count_loop:\n  shr ax, 1\n  adc bx, 0\n  loop .count_loop",
        ]),
        "35_merge_vectors" => Some(&[
            "Pass `vec1`, `vec2`, `vec3`, and `[vec_len]` on the stack, set up a `bp` stack frame, and walk `vec1` forward while walking `vec2` backward.",
            "Inside your function, point `si` to `vec1`, `bx` to `vec2 + (n - 1) * 2`, and `di` to `vec3`. Track an iteration index and test bit 0 (`test dx, 1`) to alternate `add` and `sub`. Afterward, loop over `vec3` and sum only elements `< 0` (`cmp reg, 0; jge .skip`).",
            "Stack frame layout if pushed as `vec_len`, `vec3`, `vec2`, `vec1` before `call`:\n  push bp / mov bp, sp\n  [bp+4] = vec1, [bp+6] = vec2, [bp+8] = vec3, [bp+10] = n\n  Clean up with `add sp, 8` after `call`.",
        ]),
        "36_redact_string" => Some(&[
            "Walk `input_str` byte by byte while tracking the original 0-based character index; copy only characters whose index does not appear in `indices`.",
            "For each non-null byte at `[si]`, scan `indices` (`cx = num_indices`) comparing the current index byte against `[bx]`. If no match is found, write the byte to `[di]` and increment `di`. Write a trailing `0` byte to `[di]` when done.",
            "Stack frame layout if pushed as `out_buf`, `[num_indices]`, `indices`, `input_str` before `call`:\n  push bp / mov bp, sp\n  [bp+4] = input_str, [bp+6] = indices, [bp+8] = num_indices, [bp+10] = out_buf\n  Remember `mov byte [di], 0` before returning.",
        ]),
        "37_splice_strings" => Some(&[
            "Implement `str_len` first (count bytes until `0`), then use it inside `splice_strings` to compute both half-lengths.",
            "Copy `len(s1) / 2` (`shr ax, 1`) bytes forward from `s1` into `s3`. For `s2`, let `L2 = str_len(s2)` and copy `L2 - (L2 / 2)` bytes starting from `s2 + L2 - 1` decrementing `si`. Finish with a null terminator `0`.",
            "Stack frame layout if pushed as `s3`, `s2`, `s1` before `call splice_strings`:\n  push bp / mov bp, sp\n  [bp+4] = s1, [bp+6] = s2, [bp+8] = s3\n  Call `str_len` by pushing the string pointer and reading the length from `ax`.",
        ]),
        _ => None,
    }
}
