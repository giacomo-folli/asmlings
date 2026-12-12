use std::{collections::HashMap, fs, path::Path, process::Command};

use crate::constants::{BOLD, DIM, GREEN, RESET, YELLOW};

pub struct AssembleOutput {
    pub code:   Vec<u8>,
    pub labels: HashMap<String, u64>,
}

pub fn assemble(asm_path: &Path) -> anyhow::Result<AssembleOutput> {
    let src = fs::read_to_string(asm_path)?;

    // Assemble in an isolated temporary directory so temp files never trigger
    // file-watcher events in `exercises/` and relative filenames avoid path
    // quoting or non-UTF-8 issues with NASM's `[map symbols ...]` directive.
    let temp_dir = tempfile::Builder::new().prefix("asmlings-").tempdir()?;
    let temp_asm_path = temp_dir.path().join("input.asm");
    let out_path = temp_dir.path().join("output.bin");
    let map_path = temp_dir.path().join("symbols.map");

    let mut modified_src = String::from("[map symbols symbols.map]\norg 0x0100\n");
    for line in src.lines() {
        let first_token = line.split_whitespace().next().map(str::to_ascii_lowercase);
        if matches!(first_token.as_deref(), Some("section" | "segment" | "org")) {
            modified_src.push_str("; ");
            modified_src.push_str(line);
        } else {
            modified_src.push_str(line);
        }
        modified_src.push('\n');
    }

    fs::write(&temp_asm_path, modified_src)?;

    let output_res = Command::new("nasm")
        .current_dir(temp_dir.path())
        .args(["-f", "bin", "-o", "output.bin", "input.asm"])
        .output();

    let output = match output_res {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            anyhow::bail!(
                "NASM is not installed or not in your PATH.\n\n  \
                {YELLOW}Asmlings requires the NASM assembler to run.{RESET}\n  \
                {BOLD}To install NASM:{RESET}\n  \
                • macOS:   {GREEN}brew install nasm{RESET}\n  \
                • Ubuntu:  {GREEN}sudo apt install nasm{RESET}\n  \
                • Arch:    {GREEN}sudo pacman -S nasm{RESET}\n  \
                • Windows: {GREEN}winget install NASM{RESET}  {DIM}(or visit https://nasm.us){RESET}"
            );
        },
        Err(e) => anyhow::bail!("Failed to execute NASM: {}", e),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("NASM syntax error:\n{}", stderr);
    }

    let code = fs::read(&out_path)?;
    let labels = parse_labels(&map_path);

    Ok(AssembleOutput { code, labels })
}

pub fn parse_labels(map_path: &Path) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    let Ok(text) = fs::read_to_string(map_path) else { return map };

    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() == 3
            && tokens[0] != "Real"
            && let Ok(addr) = u64::from_str_radix(tokens[0], 16)
        {
            let label = tokens[2].trim_start_matches('%');
            if !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '_') {
                map.insert(label.to_string(), addr);
            }
        }
    }

    map
}
