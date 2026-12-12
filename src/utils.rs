use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    execute,
    style::ResetColor,
    terminal::{Clear, ClearType},
};

pub fn enable_ansi_support() {
    // Executing a no-op crossterm style command initializes Windows console
    // virtual terminal processing without manual Win32 FFI.
    let _ = execute!(io::stdout(), ResetColor);
}

pub fn clear_screen() {
    let mut stdout = io::stdout();
    let _ = execute!(stdout, Clear(ClearType::All), Clear(ClearType::Purge), MoveTo(0, 0));
    let _ = stdout.flush();
}
