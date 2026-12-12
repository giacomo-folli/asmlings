use std::{fs, path::Path};

const COMPLETE_MARKER: &str = "__complete__";

/// Reads the current exercise index from the state file.
///
/// Supports exercise names (the current format), the completion marker, and
/// legacy 0-based numeric indices from older versions of Asmlings.
pub fn read_current_index(state_path: &Path, exercise_names: &[&str]) -> usize {
    let Ok(raw) = fs::read_to_string(state_path) else {
        return 0;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return 0;
    }
    if trimmed == COMPLETE_MARKER {
        return exercise_names.len();
    }
    if let Some(pos) = exercise_names.iter().position(|&name| name == trimmed) {
        return pos;
    }
    // Backwards compatibility with legacy numeric indices
    if let Ok(legacy_idx) = trimmed.parse::<usize>() {
        return legacy_idx.min(exercise_names.len());
    }
    0
}

/// Persists the current exercise by name (or completion marker when past the last exercise).
pub fn write_current_index(
    state_path: &Path,
    index: usize,
    exercise_names: &[&str],
) -> anyhow::Result<()> {
    let value = exercise_names.get(index).copied().unwrap_or(COMPLETE_MARKER);
    fs::write(state_path, value)?;
    Ok(())
}
