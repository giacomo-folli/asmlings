use crate::constants::*;

pub fn term_width() -> usize {
    crossterm::terminal::size().map(|(cols, _)| cols as usize).unwrap_or(80)
}

pub fn rule(ch: &str, w: usize) {
    let inner = w.saturating_sub(2);
    println!("  {DIM}{}{RESET}", ch.repeat(inner));
}

pub fn banner(w: usize, version: &str) {
    let inner = w.saturating_sub(4);
    let title = "A S M L I N G S";
    let sub = "x86 · 16-bit assembly exercises";
    let ver_tag = format!("v{version}");

    let left = format!("  {title}  ·  {sub}  ");
    let right = format!("  {ver_tag}  ");
    let pad = inner.saturating_sub(left.chars().count() + right.chars().count());

    println!();
    println!("  {BOLD}┌{}┐{RESET}", "─".repeat(inner));
    println!(
        "  {BOLD}│{RESET}{BOLD}{left}{RESET}{DIM}{}{right}{RESET}{BOLD}│{RESET}",
        " ".repeat(pad)
    );
    println!("  {BOLD}└{}┘{RESET}", "─".repeat(inner));
    println!();
}

pub fn progress_bar(current: usize, total: usize, w: usize) {
    let clamped = current.min(total);
    let label = format!("  {} / {}  ", clamped, total);
    let bar_w = w.saturating_sub(2 + label.chars().count());
    let filled = if total == 0 { 0 } else { clamped * bar_w / total };
    let empty = bar_w.saturating_sub(filled);

    println!(
        "  {GREEN}{}{RESET}{DIM}{}{RESET}{DIM}{label}{RESET}",
        "█".repeat(filled),
        "░".repeat(empty),
    );
}
