use std::{
    collections::{BTreeSet, HashMap},
    fs,
};

use tempfile::TempDir;

use crate::{
    commands::init_mode_in_path,
    emulator::run_exercise,
    exercise::Exercise,
    exercise_tests::ExerciseName,
    harness::get_test_suite,
    hints::get_hints,
};

fn extract_templates() -> TempDir {
    let dir = TempDir::new().unwrap();
    init_mode_in_path(dir.path().to_path_buf(), false).unwrap();
    dir
}

#[test]
fn e2e_registry_templates_and_hints_are_aligned() {
    let dir = extract_templates();

    let template_names: BTreeSet<String> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("asm"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();

    let registered_names: BTreeSet<String> =
        ExerciseName::all_names().iter().map(|s| (*s).to_string()).collect();

    assert_eq!(
        template_names, registered_names,
        "Embedded template_exercises/ files and ExerciseName registry must match 1:1"
    );

    for name in &registered_names {
        assert!(
            get_test_suite(name).is_some(),
            "Missing test suite for exercise '{name}'"
        );
        let hints = get_hints(name)
            .unwrap_or_else(|| panic!("Missing tiered hints for exercise '{name}'"));
        assert_eq!(
            hints.len(),
            3,
            "Exercise '{name}' should have 3 progressive hint tiers, found {}",
            hints.len()
        );
        for (tier, hint) in hints.iter().enumerate() {
            assert!(
                !hint.trim().is_empty(),
                "Hint tier {} for exercise '{name}' must not be empty",
                tier + 1
            );
        }
    }
}

#[test]
fn e2e_all_unmodified_templates_assemble_run_and_fail() {
    let dir = extract_templates();

    for name in ExerciseName::all_names() {
        let path = dir.path().join(format!("{name}.asm"));
        let ex = Exercise::load(path).unwrap();
        let results = run_exercise(&ex).unwrap_or_else(|e| {
            panic!(
                "Unmodified template '{name}' failed with error instead of failing assertions: {e}"
            );
        });

        assert!(
            !results.is_empty(),
            "Exercise '{name}' produced no assertion results"
        );
        assert!(
            !results.iter().all(|r| r.passed),
            "Unmodified template '{name}' unexpectedly passed all assertions without edits"
        );
    }
}

#[test]
fn e2e_infinite_loop_is_detected() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("01_bare_metal.asm");
    fs::write(
        &path,
        "global _start\nsection .text\n_start:\n    jmp $\n    hlt\n",
    )
    .unwrap();

    let ex = Exercise::load(path).unwrap();
    let err = run_exercise(&ex).expect_err("Infinite loop should return an error");
    let msg = err.to_string().to_lowercase();
    assert!(
        msg.contains("infinite loop") || msg.contains("instruction limit"),
        "Unexpected error message: {err}"
    );
}

#[test]
fn e2e_subroutine_infinite_loop_is_detected() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("32_abs_val.asm");
    fs::write(
        &path,
        "global _start\nsection .text\n_start:\n    call abs_val\n    hlt\nabs_val:\n    jmp $\n    ret\n",
    )
    .unwrap();

    let ex = Exercise::load(path).unwrap();
    let err = run_exercise(&ex).expect_err("Subroutine infinite loop should return an error");
    let msg = err.to_string().to_lowercase();
    assert!(
        msg.contains("infinite loop") || msg.contains("instruction limit"),
        "Unexpected error message: {err}"
    );
}

#[test]
fn e2e_subroutine_without_ret_errors() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("32_abs_val.asm");
    fs::write(
        &path,
        "global _start\nsection .text\n_start:\n    call abs_val\n    hlt\nabs_val:\n    hlt\n",
    )
    .unwrap();

    let ex = Exercise::load(path).unwrap();
    let err =
        run_exercise(&ex).expect_err("Subroutine that halts instead of returning should error");
    let msg = err.to_string().to_lowercase();
    assert!(
        msg.contains("did not return"),
        "Unexpected error message: {err}"
    );
}

#[test]
fn e2e_multi_case_and_flag_checks_reject_hardcoding() {
    let dir = TempDir::new().unwrap();

    // Hardcoding 0x0015 must fail 03_addition's second test case
    let p03 = dir.path().join("03_addition.asm");
    fs::write(&p03, "_start:\n    mov bx, 0x0015\n    hlt\n").unwrap();
    let res03 = run_exercise(&Exercise::load(p03).unwrap()).unwrap();
    assert!(!res03.iter().all(|r| r.passed), "Hardcoded 03_addition must fail");

    // Forgetting `xor dx, dx` must fail 15_div because DX is pre-seeded non-zero
    let p15 = dir.path().join("15_div.asm");
    fs::write(&p15, "_start:\n    div bx\n    hlt\n").unwrap();
    let res15 = run_exercise(&Exercise::load(p15).unwrap()).unwrap();
    assert!(!res15.iter().all(|r| r.passed), "15_div without zeroing DX must fail");

    // Hardcoding 10 must fail 34_popcount's 0x0000 and 0xFFFF cases
    let p34 = dir.path().join("34_popcount.asm");
    fs::write(&p34, "_start:\n    mov bx, 10\n    hlt\n").unwrap();
    let res34 = run_exercise(&Exercise::load(p34).unwrap()).unwrap();
    assert!(!res34.iter().all(|r| r.passed), "Hardcoded 34_popcount must fail");

    // Using `add dx, cx` instead of `adc dx, cx` must fail 27_carry_flag
    let p27 = dir.path().join("27_carry_flag.asm");
    fs::write(&p27, "_start:\n    add ax, bx\n    add dx, cx\n    hlt\n").unwrap();
    let res27 = run_exercise(&Exercise::load(p27).unwrap()).unwrap();
    assert!(!res27.iter().all(|r| r.passed), "27_carry_flag without adc must fail");
}

fn reference_solutions() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        (
            "01_bare_metal",
            "global _start\nsection .text\n_start:\n    mov ax, 0x1337\n    hlt\n",
        ),
        (
            "02_halves",
            "global _start\nsection .text\n_start:\n    mov ah, 0xAB\n    mov al, 0xCD\n    hlt\n",
        ),
        (
            "03_addition",
            "global _start\nsection .text\n_start:\n    add bx, 0x0005\n    hlt\n",
        ),
        (
            "04_subtraction",
            "global _start\nsection .text\n_start:\n    sub cx, 0x000F\n    hlt\n",
        ),
        (
            "05_reg_to_reg",
            "global _start\nsection .text\n_start:\n    mov dx, ax\n    hlt\n",
        ),
        (
            "06_bitwise_and",
            "global _start\nsection .text\n_start:\n    and ax, 0x00FF\n    hlt\n",
        ),
        (
            "07_bitwise_or",
            "global _start\nsection .text\n_start:\n    or bx, 0x00F0\n    hlt\n",
        ),
        (
            "08_xor",
            "global _start\nsection .text\n_start:\n    xor cx, cx\n    xor dx, dx\n    hlt\n",
        ),
        (
            "09_shift_left",
            "global _start\nsection .text\n_start:\n    shl ax, 4\n    hlt\n",
        ),
        (
            "10_stack",
            "global _start\nsection .text\n_start:\n    push ax\n    pop bx\n    hlt\n",
        ),
        (
            "11_bitwise_not",
            "global _start\nsection .text\n_start:\n    not ax\n    hlt\n",
        ),
        (
            "12_shift_right",
            "global _start\nsection .text\n_start:\n    shr bx, 3\n    hlt\n",
        ),
        (
            "13_inc_dec",
            "global _start\nsection .text\n_start:\n    inc ax\n    inc ax\n    inc ax\n    dec ax\n    hlt\n",
        ),
        (
            "14_mul",
            "global _start\nsection .text\n_start:\n    mul bx\n    hlt\n",
        ),
        (
            "15_div",
            "global _start\nsection .text\n_start:\n    xor dx, dx\n    div bx\n    hlt\n",
        ),
        (
            "16_neg",
            "global _start\nsection .text\n_start:\n    neg ax\n    hlt\n",
        ),
        (
            "17_cmp",
            "global _start\nsection .text\n_start:\n    cmp ax, 0x000A\n    je .eq\n    mov bx, 0x0002\n    jmp .done\n.eq:\n    mov bx, 0x0001\n.done:\n    hlt\n",
        ),
        (
            "18_jmp",
            "global _start\nsection .text\n_start:\n    mov ax, 0x1111\n    jmp .target\n    mov ax, 0x2222\n.target:\n    hlt\n",
        ),
        (
            "19_jz",
            "global _start\nsection .text\n_start:\n    cmp ax, 0\n    jz .is_zero\n    mov bx, 0x0002\n    jmp .done\n.is_zero:\n    mov bx, 0x0001\n.done:\n    hlt\n",
        ),
        (
            "20_loop",
            "global _start\nsection .text\n_start:\n    xor ax, ax\n    mov cx, 4\n.l:\n    add ax, 3\n    loop .l\n    hlt\n",
        ),
        (
            "21_read_mem",
            "global _start\nsection .text\n_start:\n    mov ax, [my_value]\n    hlt\nsection .data\nmy_value: dw 0xDEAD\n",
        ),
        (
            "22_write_mem",
            "global _start\nsection .text\n_start:\n    mov ax, 0x0007\n    add ax, 0x0008\n    mov [result], ax\n    hlt\nsection .data\nresult: dw 0x0000\n",
        ),
        (
            "23_reg_ind_address",
            "global _start\nsection .text\n_start:\n    mov bx, treasure\n    mov ax, [bx]\n    hlt\nsection .data\ntreasure: dw 0xF00D\n",
        ),
        (
            "24_source_index",
            "global _start\nsection .text\n_start:\n    mov si, numbers\n    xor bx, bx\n    mov cx, 3\n.sum:\n    mov ax, [si]\n    add bx, ax\n    add si, 2\n    loop .sum\n    hlt\nsection .data\nnumbers: dw 0x0001, 0x0002, 0x0003\n",
        ),
        (
            "25_subroutines",
            "global _start\nsection .text\n_start:\n    mov ax, 0x0009\n    call double\n    hlt\ndouble:\n    shl ax, 1\n    ret\n",
        ),
        (
            "26_xchg",
            "global _start\nsection .text\n_start:\n    xchg ax, bx\n    hlt\n",
        ),
        (
            "27_carry_flag",
            "global _start\nsection .text\n_start:\n    add ax, bx\n    adc dx, cx\n    hlt\n",
        ),
        (
            "28_bit_check",
            "global _start\nsection .text\n_start:\n    test ax, 1\n    jnz bit_set\n    jmp bit_clear\nbit_set:\n    mov bx, 0x0001\n    hlt\nbit_clear:\n    mov bx, 0x0000\n    hlt\n",
        ),
        (
            "29_pusha_popa",
            "global _start\nsection .text\n_start:\n    mov ax, 0x0001\n    mov bx, 0x0002\n    mov cx, 0x0003\n    pusha\n    call clobber\n    popa\n    hlt\nclobber:\n    xor ax, ax\n    xor bx, bx\n    xor cx, cx\n    ret\n",
        ),
        (
            "30_sign_comp",
            "global _start\nsection .text\n_start:\n    cmp ax, 0\n    jl is_negative\n    jmp is_positive\nis_negative:\n    mov bx, 0xFFFF\n    hlt\nis_positive:\n    mov bx, 0x0001\n    hlt\n",
        ),
        (
            "31_rol",
            "global _start\nsection .text\n_start:\n    rol ax, 1\n    hlt\n",
        ),
        (
            "32_abs_val",
            "global _start\nsection .text\n_start:\n    mov ax, 0xFFF6\n    call abs_val\n    hlt\nabs_val:\n    cmp ax, 0\n    jge .done\n    neg ax\n.done:\n    ret\n",
        ),
        (
            "33_max",
            "global _start\nsection .text\n_start:\n    mov si, numbers\n    mov cx, 5\n    mov ax, 0x0000\n.loop:\n    cmp [si], ax\n    jbe .skip\n    mov ax, [si]\n.skip:\n    add si, 2\n    loop .loop\n    hlt\nsection .data\nnumbers: dw 0x000A, 0x002F, 0x0017, 0x003E, 0x0008\n",
        ),
        (
            "34_popcount",
            "global _start\nsection .text\n_start:\n    xor bx, bx\n    mov cx, 16\n.loop:\n    shr ax, 1\n    adc bx, 0\n    loop .loop\n    hlt\n",
        ),
        (
            "35_merge_vectors",
            r#"global _start
section .text
_start:
    push word [vec_len]
    push vec3
    push vec2
    push vec1
    call merge_vectors
    add sp, 8

    mov si, vec3
    mov cx, [vec_len]
    xor ax, ax
.sum_neg:
    mov bx, [si]
    cmp bx, 0
    jge .next
    add ax, bx
.next:
    add si, 2
    loop .sum_neg
    hlt

; merge_vectors(vec1, vec2, vec3, n)
merge_vectors:
    push bp
    mov bp, sp
    mov si, [bp+4]      ; vec1
    mov bx, [bp+6]      ; vec2
    mov di, [bp+8]      ; vec3
    mov cx, [bp+10]     ; n

    mov ax, cx
    dec ax
    shl ax, 1
    add bx, ax          ; bx -> &vec2[n-1]

    xor dx, dx          ; iteration index
.loop:
    mov ax, [si]
    test dx, 1
    jnz .sub
    add ax, [bx]
    jmp .store
.sub:
    sub ax, [bx]
.store:
    mov [di], ax
    add si, 2
    sub bx, 2
    add di, 2
    inc dx
    loop .loop

    pop bp
    ret

section .data
    vec1:    dw 5, -2, 9, 0, -7, 3
    vec2:    dw 1, 4, -3, 8, 2, -6
    vec_len: dw 6
    vec3:    times 6 dw 0
"#,
        ),
        (
            "36_redact_string",
            r#"global _start
section .text
_start:
    push out_buf
    push word [num_indices]
    push indices
    push input_str
    call redact
    add sp, 8
    hlt

; redact(input_str, indices, num_indices, out_buf)
redact:
    push bp
    mov bp, sp
    mov si, [bp+4]      ; input_str
    mov di, [bp+10]     ; out_buf
    xor dl, dl          ; current index in input_str

.char_loop:
    mov al, [si]
    cmp al, 0
    je .done

    mov bx, [bp+6]      ; indices
    mov cx, [bp+8]      ; num_indices
.check_idx:
    cmp dl, [bx]
    je .skip_char
    inc bx
    loop .check_idx

    mov [di], al
    inc di
.skip_char:
    inc si
    inc dl
    jmp .char_loop

.done:
    mov byte [di], 0
    pop bp
    ret

section .data
    input_str:   db "Hello world!", 0
    indices:     db 1, 4, 4, 9, 50
    num_indices: dw 5
    out_buf:     times 256 db 0
"#,
        ),
        (
            "37_splice_strings",
            r#"global _start
section .text
_start:
    push s3
    push s2
    push s1
    call splice_strings
    add sp, 6
    hlt

; splice_strings(s1, s2, s3)
splice_strings:
    push bp
    mov bp, sp

    ; len(s1) / 2 -> copy from s1 forward
    push word [bp+4]
    call str_len
    add sp, 2
    shr ax, 1
    mov cx, ax
    mov si, [bp+4]
    mov di, [bp+8]
    jcxz .second_part
.copy_s1:
    mov al, [si]
    mov [di], al
    inc si
    inc di
    loop .copy_s1

.second_part:
    ; len(s2) -> copy (len - len/2) bytes from end of s2 backwards
    push word [bp+6]
    call str_len
    add sp, 2
    mov bx, ax          ; bx = L2
    mov dx, ax
    shr dx, 1           ; dx = L2 / 2
    mov cx, bx
    sub cx, dx          ; cx = L2 - L2/2
    jcxz .terminate

    mov si, [bp+6]
    add si, bx
    dec si              ; si = &s2[L2 - 1]
.copy_s2:
    mov al, [si]
    mov [di], al
    dec si
    inc di
    loop .copy_s2

.terminate:
    mov byte [di], 0
    pop bp
    ret

; str_len(str_ptr) -> AX = length
str_len:
    push bp
    mov bp, sp
    push si
    mov si, [bp+4]
    xor ax, ax
.len_loop:
    cmp byte [si], 0
    je .len_done
    inc si
    inc ax
    jmp .len_loop
.len_done:
    pop si
    pop bp
    ret

section .data
    s1: db "hello world!", 0
        times 20 db 0
    s2: db "goodnight", 0
        times 20 db 0
    s3: times 64 db 0
"#,
        ),
    ])
}

#[test]
fn e2e_all_reference_solutions_pass() {
    let dir = TempDir::new().unwrap();
    let solutions = reference_solutions();

    assert_eq!(
        solutions.len(),
        ExerciseName::all_names().len(),
        "Every registered exercise must have a reference solution in e2e_tests"
    );

    for name in ExerciseName::all_names() {
        let src = solutions
            .get(name)
            .unwrap_or_else(|| panic!("Missing reference solution for '{name}'"));
        let path = dir.path().join(format!("{name}.asm"));
        fs::write(&path, src).unwrap();

        let ex = Exercise::load(path).unwrap();
        let results = run_exercise(&ex).unwrap_or_else(|e| {
            panic!("Reference solution for '{name}' errored during emulation: {e}");
        });

        assert!(
            !results.is_empty(),
            "Reference solution for '{name}' produced no assertions"
        );
        for res in &results {
            assert!(
                res.passed,
                "Reference solution for '{name}' failed assertion '{}': expected {}, got {}",
                res.name_str, res.expected_str, res.actual_str
            );
        }
    }
}
