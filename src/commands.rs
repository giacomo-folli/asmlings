use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::channel,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use notify::{EventKind, RecursiveMode, Watcher};
use rust_embed::RustEmbed;

use crate::{
    constants::*,
    emulator::run_exercise,
    exercise::Exercise,
    exercise_tests::ExerciseName,
    state::{read_current_index, write_current_index},
    ui::{banner, progress_bar, rule, term_width},
};

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(150);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const WATCH_PROMPT: &str =
    "Watching for file changes... (Press q to quit, h for hint, s to skip, b to go back)";

#[derive(RustEmbed)]
#[folder = "template_exercises/"]
struct TemplateExercises;

fn extract_template(file_path: &str, out_path: &Path) -> anyhow::Result<()> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = TemplateExercises::get(file_path)
        .ok_or_else(|| anyhow::anyhow!("Embedded template '{file_path}' not found"))?;
    fs::write(out_path, file.data)?;
    Ok(())
}

pub fn init_mode(force: bool) -> anyhow::Result<()> {
    init_mode_in_path(PathBuf::from(EXERCISES_FOLDER), force)
}

pub fn init_mode_in_path(dir: PathBuf, force: bool) -> anyhow::Result<()> {
    let dir_exists = dir.exists();
    let names = ExerciseName::all_names();

    if dir_exists && !force {
        let mut count = 0;
        for file_path in TemplateExercises::iter() {
            let out_path = dir.join(file_path.as_ref());
            if !out_path.exists() {
                extract_template(&file_path, &out_path)?;
                count += 1;
            }
        }

        let state_path = dir.join(STATE_FILE);
        if !state_path.exists() {
            write_current_index(&state_path, 0, names)?;
        }

        if count > 0 {
            println!(
                "  {GREEN}✓{RESET} {BOLD}Added {count} new exercise(s) to '{}'!{RESET}",
                dir.display()
            );
        } else {
            println!(
                "  {YELLOW}⚠  Directory '{}' already exists and all exercises are present.{RESET}",
                dir.display()
            );
            println!("  {DIM}No new exercises were added.{RESET}");
        }
        return Ok(());
    }

    if dir_exists && force {
        fs::remove_dir_all(&dir)?;
    }

    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    write_current_index(&dir.join(STATE_FILE), 0, names)?;

    let mut count = 0;
    for file_path in TemplateExercises::iter() {
        let out_path = dir.join(file_path.as_ref());
        extract_template(&file_path, &out_path)?;
        count += 1;
    }

    if force && dir_exists {
        println!("  {GREEN}✓{RESET} {BOLD}Force-initialized '{}' folder!{RESET}", dir.display());
        println!("  {DIM}Overwrote all {} exercises and reset progress.{RESET}", count);
    } else {
        println!("  {GREEN}✓{RESET} {BOLD}Initialized {} folder!{RESET}", dir.display());
        println!("  {DIM}Extracted {} exercises.{RESET}", count);
        println!("  {DIM}Run {RESET}{BLUE}asmlings start{RESET}{DIM} to begin.{RESET}");
    }

    Ok(())
}

fn resolve_exercises() -> anyhow::Result<(PathBuf, Vec<PathBuf>, PathBuf)> {
    let exercises_dir = PathBuf::from(EXERCISES_FOLDER);
    if !exercises_dir.is_dir() {
        anyhow::bail!("Could not find exercises/ directory");
    }

    let state_path = exercises_dir.join(STATE_FILE);
    let paths = ExerciseName::all_names()
        .iter()
        .map(|name| exercises_dir.join(format!("{name}.asm")))
        .collect();

    Ok((exercises_dir, paths, state_path))
}

pub fn run_workflow(auto_advance: bool) -> anyhow::Result<()> {
    let w = term_width();
    let names = ExerciseName::all_names();

    let (exercises_dir, paths, state_path) = resolve_exercises()?;

    if paths.is_empty() {
        println!("  {YELLOW}no .asm exercises found in {}{RESET}", exercises_dir.display());
        return Ok(());
    }

    let total = paths.len();
    let current = read_current_index(&state_path, names);

    banner(w, env!("CARGO_PKG_VERSION"));

    if current >= total {
        println!(
            "  {GREEN_BG} COMPLETE {RESET}  {BOLD}All {total} exercises done. You're an assembly \
             wizard.{RESET}"
        );
        println!();
        return Ok(());
    }

    let ex = Exercise::load(paths[current].clone())?;
    let display_name = ex.name.replace('_', " ");

    println!("  {DIM}exercise {}/{total}{RESET}  {BOLD}{display_name}{RESET}", current + 1);
    rule("─", w);
    println!();

    let mut displayed_progress = current;

    match run_exercise(&ex) {
        Err(e) => {
            println!("  {RED}✗  error:{RESET} {e}");
        },
        Ok(results) => {
            let mut all_passed = true;

            for res in &results {
                if res.passed {
                    println!(
                        "  {GREEN}✓{RESET}  {BLUE}{:<12}{RESET}  {DIM}=={RESET}  {GREEN}{}{RESET}",
                        res.name_str, res.expected_str
                    );
                } else {
                    println!(
                        "  {RED}✗{RESET}  {BLUE}{:<12}{RESET}  {DIM}expected{RESET} \
                         {GREEN}{:<8}{RESET} {DIM}got{RESET} {RED}{}{RESET}",
                        res.name_str, res.expected_str, res.actual_str
                    );
                    all_passed = false;
                }
            }

            println!();

            if all_passed {
                println!("  {GREEN_BG} PASS {RESET}  {BOLD}All assertions passed.{RESET}");
                if auto_advance {
                    write_current_index(&state_path, current + 1, names)?;
                    displayed_progress = current + 1;
                }

                if current + 1 >= total {
                    println!(
                        "\n  {GREEN_BG} COMPLETE {RESET}  {BOLD}You've finished every \
                         exercise!{RESET}"
                    );
                } else {
                    let next = Exercise::load(paths[current + 1].clone())?;
                    let next_display = next.name.replace('_', " ");
                    println!(
                        "  {DIM}next up  {RESET}{BLUE}exercises/{}.asm{RESET}  \
                         {DIM}({next_display}){RESET}",
                        next.name
                    );
                }
            } else {
                println!(
                    "  {RED_BG} FAIL {RESET}  fix the assertions above and save the file to \
                     re-run{RESET}"
                );
                println!("  {DIM}file     {RESET}{BLUE}exercises/{}.asm{RESET}", ex.name);
            }
        },
    }

    println!();
    rule("─", w);
    progress_bar(displayed_progress, total, w);
    println!();

    Ok(())
}

fn get_current_exercise() -> anyhow::Result<Option<Exercise>> {
    let (_, paths, state_path) = resolve_exercises()?;
    let names = ExerciseName::all_names();

    if paths.is_empty() {
        return Ok(None);
    }

    let current = read_current_index(&state_path, names);
    if current >= paths.len() {
        return Ok(None);
    }

    let ex = Exercise::load(paths[current].clone())?;
    Ok(Some(ex))
}

/// Returns true when a filesystem notification corresponds to creating or modifying an `.asm` file.
///
/// Includes `Create` events so atomic save-by-rename editors (Vim, Neovim, Emacs, VS Code)
/// reliably trigger a re-run, while ignoring non-`.asm` files like `.asmlings_state` or `.swp`.
pub(crate) fn is_relevant_asm_event(event: &notify::Event) -> bool {
    let relevant_kind = matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_));
    relevant_kind
        && event
            .paths
            .iter()
            .any(|p| p.extension().and_then(|e| e.to_str()) == Some("asm"))
}

struct RawModeGuard {
    active: bool,
}

impl RawModeGuard {
    fn enable() -> Self {
        Self { active: enable_raw_mode().is_ok() }
    }

    /// Temporarily restores normal terminal output processing while printing so `\n`
    /// renders cleanly without raw-mode staircase artifacts.
    fn with_cooked_output<F: FnOnce()>(&self, f: F) {
        if self.active {
            let _ = disable_raw_mode();
        }
        f();
        if self.active {
            let _ = enable_raw_mode();
        }
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = disable_raw_mode();
        }
    }
}

fn render_watch_view(guard: &RawModeGuard, auto_advance: bool) {
    guard.with_cooked_output(|| {
        crate::utils::clear_screen();
        if let Err(e) = run_workflow(auto_advance) {
            println!("  {RED}Fatal error running workflow:{RESET} {e}");
        }
        println!("  {DIM}{WATCH_PROMPT}{RESET}");
    });
}

fn print_hint(guard: &RawModeGuard, hint_level: usize) -> usize {
    let mut next_level = hint_level;
    guard.with_cooked_output(|| {
        if let Ok(Some(ex)) = get_current_exercise() {
            if let Some(hints) = crate::hints::get_hints(&ex.name) {
                let total = hints.len();
                if hint_level < total {
                    let hint = hints[hint_level];
                    let shown_num = hint_level + 1;
                    println!();
                    println!(
                        "  {YELLOW}💡 Hint {shown_num}/{total} for {BOLD}{}{RESET}{YELLOW}:{RESET}",
                        ex.name
                    );
                    println!("  {DIM}──────────────────────────────────────────{RESET}");
                    for line in hint.lines() {
                        println!("  {YELLOW}{line}{RESET}");
                    }
                    println!("  {DIM}──────────────────────────────────────────{RESET}");
                    if shown_num < total {
                        println!("  {DIM}Press h again for a more detailed hint ({}/{total}).{RESET}", shown_num + 1);
                    }
                    println!();
                    next_level = hint_level + 1;
                } else {
                    println!(
                        "\n  {DIM}All {total} hints for {} have already been shown.{RESET}\n",
                        ex.name
                    );
                }
            } else {
                println!("\n  {YELLOW}⚠  No hint available for {}{RESET}\n", ex.name);
            }
        } else {
            println!("\n  {YELLOW}⚠  Could not load current exercise to show hint.{RESET}\n");
        }
        println!("  {DIM}{WATCH_PROMPT}{RESET}");
    });
    next_level
}

pub fn watch_mode() -> anyhow::Result<()> {
    let exercises_dir = PathBuf::from(EXERCISES_FOLDER);
    if !exercises_dir.is_dir() {
        anyhow::bail!("Could not find exercises/ directory to watch");
    }

    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    })?;
    watcher.watch(&exercises_dir, RecursiveMode::Recursive)?;

    let guard = RawModeGuard::enable();
    render_watch_view(&guard, true);

    let names = ExerciseName::all_names();
    let mut pending_run: Option<Instant> = None;
    let mut hint_level: usize = 0;

    loop {
        // Drain any queued filesystem events and coalesce bursts with a trailing debounce.
        while let Ok(res) = rx.try_recv() {
            match res {
                Ok(event) if is_relevant_asm_event(&event) => {
                    pending_run = Some(Instant::now() + DEBOUNCE_WINDOW);
                },
                Ok(_) => {},
                Err(e) => {
                    guard.with_cooked_output(|| {
                        println!("  {RED}Watch error:{RESET} {:?}", e);
                    });
                },
            }
        }

        if let Some(deadline) = pending_run
            && Instant::now() >= deadline
        {
            pending_run = None;
            render_watch_view(&guard, true);
            hint_level = 0;
        }

        if guard.active {
            if event::poll(POLL_INTERVAL)?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                let is_ctrl_c =
                    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
                if is_ctrl_c {
                    guard.with_cooked_output(|| println!("  {DIM}Bye!{RESET}"));
                    return Ok(());
                }

                if let KeyCode::Char(c) = key.code {
                    match c.to_ascii_lowercase() {
                        'h' => {
                            hint_level = print_hint(&guard, hint_level);
                        },
                        's' => {
                            if let Ok((_, paths, state_path)) = resolve_exercises() {
                                let current = read_current_index(&state_path, names);
                                if current < paths.len()
                                    && write_current_index(&state_path, current + 1, names).is_ok()
                                {
                                    pending_run = None;
                                    render_watch_view(&guard, false);
                                    hint_level = 0;
                                }
                            }
                        },
                        'b' => {
                            if let Ok((_, _, state_path)) = resolve_exercises() {
                                let current = read_current_index(&state_path, names);
                                if current > 0
                                    && write_current_index(&state_path, current - 1, names).is_ok()
                                {
                                    pending_run = None;
                                    render_watch_view(&guard, false);
                                    hint_level = 0;
                                }
                            }
                        },
                        'q' => {
                            guard.with_cooked_output(|| println!("  {DIM}Bye!{RESET}"));
                            return Ok(());
                        },
                        _ => {},
                    }
                }
            }
        } else {
            // Non-interactive stdin fallback: wait for file events or debounce deadline.
            let wait = pending_run
                .map(|d| d.saturating_duration_since(Instant::now()))
                .unwrap_or(POLL_INTERVAL);
            match rx.recv_timeout(wait) {
                Ok(Ok(event)) if is_relevant_asm_event(&event) => {
                    pending_run = Some(Instant::now() + DEBOUNCE_WINDOW);
                },
                Ok(Err(e)) => println!("  {RED}Watch error:{RESET} {:?}", e),
                Ok(Ok(_)) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {},
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }
}

pub fn debug_exercise() -> anyhow::Result<()> {
    let (exercises_dir, paths, state_path) = resolve_exercises()?;
    let names = ExerciseName::all_names();

    if paths.is_empty() {
        anyhow::bail!("No .asm exercises found in {}", exercises_dir.display());
    }

    let current = read_current_index(&state_path, names);
    let total = paths.len();

    if current >= total {
        println!("  {GREEN_BG} COMPLETE {RESET}  All exercises already done, nothing to debug.");
        return Ok(());
    }

    let ex = Exercise::load(paths[current].clone())?;
    let out_path = exercises_dir.join(format!("{}.bin", ex.name));

    let assembled = crate::assembler::assemble(&paths[current])?;
    fs::write(&out_path, &assembled.code)?;

    println!("  {GREEN}✓{RESET}  {BOLD}Dumped binary:{RESET} {BLUE}{}{RESET}", out_path.display());
    println!("  {DIM}size     {RESET}{} bytes", assembled.code.len());

    if !assembled.labels.is_empty() {
        println!("  {DIM}labels:{RESET}");
        let mut labels: Vec<_> = assembled.labels.iter().collect();
        labels.sort_by_key(|(_, addr)| *addr);
        for (name, addr) in labels {
            println!("    {BLUE}{name}{RESET}  {DIM}@ 0x{addr:04x}{RESET}");
        }
    }

    println!();
    println!("  {DIM}ndisasm -b 16 -o 0x100 {}{RESET}", out_path.display());
    println!(
        "  {DIM}objdump -b binary -m i8086 -M intel -D --adjust-vma=0x100 {}{RESET}",
        out_path.display()
    );

    Ok(())
}
