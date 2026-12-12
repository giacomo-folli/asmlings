use std::{fs, path::PathBuf};

use tempfile::TempDir;

use crate::{
    assembler::{assemble, parse_labels},
    commands::is_relevant_asm_event,
    emulator::run_exercise,
    exercise::Exercise,
    exercise_tests::ExerciseName,
    state::{read_current_index, write_current_index},
};

const SAMPLE_EXERCISES: &[&str] = &["01_a", "02_b", "03_c", "04_d", "05_e"];

// read_current_index / write_current_index
fn tmp_state(dir: &TempDir) -> PathBuf {
    dir.path().join(".asmlings_state")
}

#[test]
fn state_roundtrip_by_name() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    write_current_index(&p, 2, SAMPLE_EXERCISES).unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), "03_c");
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 2);
}

#[test]
fn state_survives_exercise_insertion() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    write_current_index(&p, 2, SAMPLE_EXERCISES).unwrap();

    // Insert a new exercise before "03_c" — progress should follow "03_c" to index 3.
    let updated_exercises = &["01_a", "01b_inserted", "02_b", "03_c", "04_d", "05_e"];
    assert_eq!(read_current_index(&p, updated_exercises), 3);
}

#[test]
fn state_complete_marker_roundtrip() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    write_current_index(&p, SAMPLE_EXERCISES.len(), SAMPLE_EXERCISES).unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), SAMPLE_EXERCISES.len());
}

#[test]
fn state_legacy_numeric_index_supported() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    fs::write(&p, "3").unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 3);

    // Out-of-bounds legacy index clamps to total exercises
    fs::write(&p, "99").unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), SAMPLE_EXERCISES.len());
}

#[test]
fn state_missing_file_returns_zero() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 0);
}

#[test]
fn state_corrupted_file_returns_zero() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    fs::write(&p, "not-a-valid-exercise").unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 0);
}

#[test]
fn state_write_overwrites_previous() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    write_current_index(&p, 1, SAMPLE_EXERCISES).unwrap();
    write_current_index(&p, 4, SAMPLE_EXERCISES).unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 4);
}

#[test]
fn state_zero_roundtrip() {
    let dir = TempDir::new().unwrap();
    let p = tmp_state(&dir);
    write_current_index(&p, 0, SAMPLE_EXERCISES).unwrap();
    assert_eq!(read_current_index(&p, SAMPLE_EXERCISES), 0);
}

// parse_labels  (map-file parser)
fn write_map(dir: &TempDir, content: &str) -> PathBuf {
    let p = dir.path().join("test.map");
    fs::write(&p, content).unwrap();
    p
}

#[test]
fn parse_labels_empty_file() {
    let dir = TempDir::new().unwrap();
    let p = write_map(&dir, "");
    let labels = parse_labels(&p);
    assert!(labels.is_empty());
}

#[test]
fn parse_labels_typical_map() {
    let dir = TempDir::new().unwrap();
    let map_content = "\
- NASM Map file ---------------------------------------------------------------

Source file:  test.asm
Output file:  test.bin

-- Symbols --------------------------------------------------------------------

---- Section .text ------------------------------------------------------------

Real              Virtual           Name
             100               100  _start
             10A               10A  result
";
    let p = write_map(&dir, map_content);
    let labels = parse_labels(&p);
    assert_eq!(labels.get("_start"), Some(&0x100));
    assert_eq!(labels.get("result"), Some(&0x10A));
}

#[test]
fn parse_labels_skips_header_row() {
    let dir = TempDir::new().unwrap();
    let map_content = "\
Real              Virtual           Name
             200               200  myLabel
";
    let p = write_map(&dir, map_content);
    let labels = parse_labels(&p);
    assert_eq!(labels.get("myLabel"), Some(&0x200));
}

#[test]
fn parse_labels_ignores_malformed_lines() {
    let dir = TempDir::new().unwrap();
    let map_content = "\
just one token
ZZZZZZZZ ZZZZZZZZ badHex
             100               100  goodLabel
";
    let p = write_map(&dir, map_content);
    let labels = parse_labels(&p);
    assert_eq!(labels.get("goodLabel"), Some(&0x100));
    assert!(!labels.contains_key("badHex"));
}

// Exercise::load  –  assertion parsing from .asm source

fn write_asm(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let p = dir.path().join(format!("{name}.asm"));
    fs::write(&p, content).unwrap();
    p
}

#[test]
fn exercise_load_name_derived_from_filename() {
    let dir = TempDir::new().unwrap();
    let p = write_asm(&dir, "01_mov_basics", "");
    let ex = Exercise::load(p).unwrap();
    assert_eq!(ex.name, "01_mov_basics");
}

#[test]
fn integration_nasm_syntax_error_returns_err() {
    let dir = TempDir::new().unwrap();
    let p = write_asm(&dir, "bad_syntax", "BITS 16\nORG 0x0100\nthis is not valid asm\n");
    assert!(assemble(&p).is_err(), "Bad ASM should produce an error from NASM");
}

#[test]
fn parse_labels_duplicate_labels() {
    let dir = TempDir::new().unwrap();
    let map_content = "\
Real              Virtual           Name
             100               100  myLabel
             200               200  myLabel
";
    let p = write_map(&dir, map_content);
    let labels = parse_labels(&p);
    assert_eq!(labels.get("myLabel"), Some(&0x200));
}

#[test]
fn parse_labels_extra_columns() {
    let dir = TempDir::new().unwrap();
    let map_content = "\
Real              Virtual           Name            Extra
             100               100  myLabel         something
";
    let p = write_map(&dir, map_content);
    let labels = parse_labels(&p);
    assert!(!labels.contains_key("myLabel"), "Rows with extra columns must be ignored");
}

// 4. Programmatic Harness Tests
#[test]
fn harness_get_test_suite_known_exercises() {
    let suite_01 = crate::harness::get_test_suite("01_bare_metal");
    assert!(suite_01.is_some());
    let s = suite_01.unwrap();
    assert_eq!(s.name, "01_bare_metal");
    assert!(s.target_label.is_none());
    assert_eq!(s.cases.len(), 1);

    let suite_32 = crate::harness::get_test_suite("32_abs_val");
    assert!(suite_32.is_some());
    let s = suite_32.unwrap();
    assert_eq!(s.name, "32_abs_val");
    assert_eq!(s.target_label, Some("abs_val"));
    assert_eq!(s.cases.len(), 4);
}

#[test]
fn harness_get_test_suite_unknown_exercise() {
    assert!(crate::harness::get_test_suite("unknown_exercise_name").is_none());
}

#[test]
fn integration_programmatic_01_bare_metal_passes() {
    let dir = TempDir::new().unwrap();
    let src = "\
BITS 16
ORG 0x0100
global _start
_start:
    mov ax, 0x1337
";
    // We name the file "01_bare_metal" to trigger the programmatic suite
    let p = write_asm(&dir, "01_bare_metal", src);
    let ex = Exercise::load(p).unwrap();
    let results = run_exercise(&ex).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].passed, "AX should equal 0x1337 under programmatic check");
    assert!(results[0].name_str.contains("Check AX"));
}

#[test]
fn integration_programmatic_32_abs_val_fails_cheat() {
    let dir = TempDir::new().unwrap();
    // Cheat implementation: just load 10 into AX, ignoring the input
    let src = "\
BITS 16
ORG 0x0100
global _start
_start:
    call abs_val
    hlt

abs_val:
    mov ax, 10
    ret
";
    let p = write_asm(&dir, "32_abs_val", src);
    let ex = Exercise::load(p).unwrap();
    let results = run_exercise(&ex).unwrap();
    // There are 4 test cases (Neg 10, Pos 7, Zero 0, Neg 1)
    // Positive 7 input should fail because the cheat always returns 10!
    assert_eq!(results.len(), 4);
    
    let pos_7_passed = results.iter()
        .find(|r| r.name_str.contains("Pos Input (7)"))
        .map(|r| r.passed)
        .unwrap_or(false);
        
    assert!(!pos_7_passed, "Cheat implementation should fail for positive input 7");
}

#[test]
fn integration_programmatic_32_abs_val_passes_correct() {
    let dir = TempDir::new().unwrap();
    // Correct absolute value implementation using jump/neg
    let src = "\
BITS 16
ORG 0x0100
global _start
_start:
    call abs_val
    hlt

abs_val:
    cmp ax, 0
    jge .done
    neg ax
.done:
    ret
";
    let p = write_asm(&dir, "32_abs_val", src);
    let ex = Exercise::load(p).unwrap();
    let results = run_exercise(&ex).unwrap();
    assert_eq!(results.len(), 4);
    assert!(results.iter().all(|r| r.passed), "Correct absolute value implementation must pass all programmatic tests");
}

#[test]
fn test_init_creates_new_dir() {
    let dir = TempDir::new().unwrap();
    let exercises_path = dir.path().join("exercises");
    
    // Ensure directory does not exist initially
    assert!(!exercises_path.exists());
    
    crate::commands::init_mode_in_path(exercises_path.clone(), false).unwrap();
    
    // Ensure directory was created
    assert!(exercises_path.exists());
    
    // Ensure files were extracted
    let mut files: Vec<_> = fs::read_dir(&exercises_path).unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name())
        .collect();
    files.sort();
    
    assert!(!files.is_empty());
    assert!(files.contains(&std::ffi::OsString::from("01_bare_metal.asm")));
    
    // Ensure state file was created and points to exercise 0
    let names = ExerciseName::all_names();
    let state_file = exercises_path.join(crate::constants::STATE_FILE);
    assert!(state_file.exists());
    assert_eq!(read_current_index(&state_file, names), 0);
}

#[test]
fn test_init_updates_existing_dir() {
    let dir = TempDir::new().unwrap();
    let exercises_path = dir.path().join("exercises");
    let names = ExerciseName::all_names();
    
    // 1. Initial creation
    crate::commands::init_mode_in_path(exercises_path.clone(), false).unwrap();
    
    // Write something to state to check it isn't reset
    let state_file = exercises_path.join(crate::constants::STATE_FILE);
    write_current_index(&state_file, 5, names).unwrap();
    
    // Modify an existing file's contents
    let bare_metal_path = exercises_path.join("01_bare_metal.asm");
    fs::write(&bare_metal_path, "modified content").unwrap();
    
    // Delete one file to see if it gets restored
    let halves_path = exercises_path.join("02_halves.asm");
    fs::remove_file(&halves_path).unwrap();
    assert!(!halves_path.exists());
    
    // 2. Re-run init
    crate::commands::init_mode_in_path(exercises_path.clone(), false).unwrap();
    
    // Verify state file was NOT overwritten/reset
    assert_eq!(read_current_index(&state_file, names), 5);
    
    // Verify modified file was NOT overwritten
    let content = fs::read_to_string(&bare_metal_path).unwrap();
    assert_eq!(content, "modified content");
    
    // Verify deleted file was restored
    assert!(halves_path.exists());
    let halves_content = fs::read_to_string(&halves_path).unwrap();
    assert_ne!(halves_content, "modified content");
    assert!(halves_content.contains("EXERCISE 2"));
}

#[test]
fn test_init_force_overwrites() {
    let dir = TempDir::new().unwrap();
    let exercises_path = dir.path().join("exercises");
    let names = ExerciseName::all_names();
    
    // 1. Initial creation
    crate::commands::init_mode_in_path(exercises_path.clone(), false).unwrap();
    
    // Write something to state to check it gets reset
    let state_file = exercises_path.join(crate::constants::STATE_FILE);
    write_current_index(&state_file, 5, names).unwrap();
    
    // Modify an existing file's contents
    let bare_metal_path = exercises_path.join("01_bare_metal.asm");
    fs::write(&bare_metal_path, "modified content").unwrap();
    
    // Create an extra unrelated file to test cleaning step
    let extra_file_path = exercises_path.join("extra_unrelated_file.txt");
    fs::write(&extra_file_path, "some content").unwrap();
    
    // 2. Re-run init with force = true
    crate::commands::init_mode_in_path(exercises_path.clone(), true).unwrap();
    
    // Verify state file WAS reset to 0
    assert_eq!(read_current_index(&state_file, names), 0);
    
    // Verify modified file WAS overwritten back to template
    let content = fs::read_to_string(&bare_metal_path).unwrap();
    assert_ne!(content, "modified content");
    assert!(content.contains("EXERCISE 1"));

    // Verify extra file was cleaned
    assert!(!extra_file_path.exists());
}

#[test]
fn assemble_handles_spaces_in_path_and_leaves_no_temp_files() {
    let dir = TempDir::new().unwrap();
    let spaced_dir = dir.path().join("my exercises folder");
    fs::create_dir_all(&spaced_dir).unwrap();

    let asm_path = spaced_dir.join("01_bare_metal.asm");
    fs::write(
        &asm_path,
        "section\t.text\n_start:\n    mov ax, [val]\n    hlt\nsection\t.data\nval: dw 0x1337\n",
    )
    .unwrap();

    let out = assemble(&asm_path).expect("NASM assembly should succeed in directory with spaces");
    assert!(!out.code.is_empty());
    assert!(out.labels.contains_key("val"), "Label 'val' should be parsed from map file");

    let entries: Vec<_> = fs::read_dir(&spaced_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name())
        .collect();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from("01_bare_metal.asm")],
        "Assembler must not leave temporary files in the exercises directory"
    );
}

#[test]
fn missing_labels_in_string_exercises_do_not_panic() {
    let dir = TempDir::new().unwrap();

    // Missing out_buf in 36_redact_string should fail the assertion gracefully
    let p36 = write_asm(
        &dir,
        "36_redact_string",
        "_start:\n    hlt\nsection .data\ninput_str: db \"Hello world!\", 0\nindices: db 1, 4, 4, 9, 50\nnum_indices: dw 5\n",
    );
    let ex36 = Exercise::load(p36).unwrap();
    let results = run_exercise(&ex36).expect("Missing verify label should not error or panic");
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|r| !r.passed && r.actual_str.contains("out_buf")));

    // Missing s1 in 37_splice_strings setup should return Err gracefully instead of panicking
    let p37 = write_asm(&dir, "37_splice_strings", "_start:\n    hlt\nsection .data\ns3: db 0\n");
    let ex37 = Exercise::load(p37).unwrap();
    let err = run_exercise(&ex37).expect_err("Missing setup label s1 should return Err");
    assert!(err.to_string().contains("s1"));
}

#[test]
fn watcher_event_filter_matches_only_asm_creates_and_modifies() {
    use notify::{
        Event, EventKind,
        event::{CreateKind, DataChange, ModifyKind, RemoveKind},
    };

    let asm_mod = Event {
        kind: EventKind::Modify(ModifyKind::Data(DataChange::Content)),
        paths: vec![PathBuf::from("exercises/01_bare_metal.asm")],
        attrs: Default::default(),
    };
    assert!(is_relevant_asm_event(&asm_mod));

    let asm_create = Event {
        kind: EventKind::Create(CreateKind::File),
        paths: vec![PathBuf::from("exercises/01_bare_metal.asm")],
        attrs: Default::default(),
    };
    assert!(is_relevant_asm_event(&asm_create));

    let state_mod = Event {
        kind: EventKind::Modify(ModifyKind::Data(DataChange::Content)),
        paths: vec![PathBuf::from("exercises/.asmlings_state")],
        attrs: Default::default(),
    };
    assert!(!is_relevant_asm_event(&state_mod));

    let swp_mod = Event {
        kind: EventKind::Modify(ModifyKind::Data(DataChange::Content)),
        paths: vec![PathBuf::from("exercises/.01_bare_metal.asm.swp")],
        attrs: Default::default(),
    };
    assert!(!is_relevant_asm_event(&swp_mod));

    let asm_remove = Event {
        kind: EventKind::Remove(RemoveKind::File),
        paths: vec![PathBuf::from("exercises/01_bare_metal.asm")],
        attrs: Default::default(),
    };
    assert!(!is_relevant_asm_event(&asm_remove));
}



