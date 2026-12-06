//! `myna skill setup` (#472): writes the Myna skill, which teaches a coding agent the `myna` command, into the skills
//! folders the user's agents read. A setup action of the CLI, not an ability: it reads no meeting, opens no database
//! and ignores the Settings switch. It only makes folders and writes `myna/SKILL.md`; it deletes and renames nothing.

use crate::ability::LIST;
use std::io::Write;
use std::path::Path;

/// `myna skill <rest>` with the home folder, `CLAUDE_CONFIG_DIR` and the app's binary: the exit code. A failed write
/// to `out` or `err` is dropped, as in the rest of the CLI.
pub fn run(rest: &[String], home: Option<&Path>, claude: Option<&Path>, bin: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if rest != ["setup"] {
        let _ = writeln!(err, "Run: myna skill setup");
        return 2;
    }
    // Never a relative path: an empty home would write .agents/skills under the folder the command was run in.
    let Some(home) = home.filter(|h| h.is_absolute()) else {
        let _ = writeln!(err, "Couldn't find your home folder: HOME isn't set to a full path.");
        return 1;
    };
    // Codex, OpenCode and Pi read ~/.agents/skills. Claude Code is found when its config folder exists; a relative
    // CLAUDE_CONFIG_DIR counts as not found, or the skill would land under the folder the command was run in.
    let claude = claude.map_or_else(|| home.join(".claude"), Path::to_path_buf);
    let found = claude.is_absolute() && claude.is_dir();
    let mut folders = vec![home.join(".agents/skills/myna")];
    if found {
        folders.push(claude.join("skills/myna"));
    }
    let text = text(bin);
    let mut code = 0;
    for f in folders {
        let file = f.join("SKILL.md");
        match std::fs::create_dir_all(&f).and_then(|()| std::fs::write(&file, &text)) {
            Ok(()) => {
                let _ = writeln!(out, "{}", file.display());
            }
            Err(e) => {
                let _ = writeln!(err, "Couldn't write {}: {e}", file.display());
                code = 1;
            }
        }
    }
    if !found {
        let _ = writeln!(out, "Claude Code wasn't found on this Mac, so its skill wasn't written.");
    }
    code
}

/// The skill, for an agent: what Myna is, the commands from `LIST`, and the app's binary for when `myna` isn't found.
fn text(bin: &Path) -> String {
    let commands: String = LIST
        .iter()
        .map(|ab| {
            let req: String = ab.args.iter().filter(|a| a.required).map(|a| format!(" <{}>", a.name)).collect();
            format!("- `myna {}{req}`: {}\n", ab.command, ab.description)
        })
        .collect();
    format!(
        r#"---
name: myna
description: Read the user's meetings recorded with Myna on this Mac, with the myna command. Use when the user asks about a meeting or a call, what someone said or decided in one, or to find something that was said.
---

# Myna

Myna records the user's meetings on this Mac. The `myna` command reads them and never changes them.

- "Me" in a transcript is the user.
- Times are hh:mm:ss from the meeting's start.

## Commands

{commands}
Find a meeting with `myna list` or `myna search`, then read it with `myna summary` or `myna transcript`. Run `myna help` for every command's options. Add `--json` to a command for one JSON object, when a script reads the answer.

A long transcript comes in parts. When the answer ends with "More from hh:mm:ss", run `myna transcript <id> --from hh:mm:ss`.

## When the shell doesn't find `myna`

Run the app's binary by its full path, in quotes, with the same command:

```sh
"{bin}" list
```

## Rules

- Never run `myna` with no command: that starts the Myna app. Run `myna help` to see the commands.
- When the answer is "Reading meetings is turned off in Myna › Settings › Meeting notes.", ask the user to turn on "Let your coding agents read your meetings" in Myna › Settings › Meeting notes, then run the command again.
"#,
        bin = bin.display()
    )
}

// Factory job 472. Each test has its own temporary home folder and a made-up path for the app's binary; none writes
// under the real home or sets an environment variable.
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const BIN: &str = "/Applications/My Apps/Myna.app/Contents/MacOS/myna";

    /// `myna skill <rest>` with `home` and `CLAUDE_CONFIG_DIR` at `claude`: exit code, stdout, stderr.
    fn skill(rest: &str, home: &Path, claude: Option<&Path>) -> (i32, String, String) {
        let rest: Vec<String> = rest.split_whitespace().map(String::from).collect();
        let (mut out, mut err) = (vec![], vec![]);
        let code = run(&rest, Some(home), claude, Path::new(BIN), &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    /// Every file and folder under `dir`, relative to it.
    fn tree(dir: &Path) -> Vec<PathBuf> {
        let mut all = vec![];
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            all.push(p.strip_prefix(dir).unwrap().to_path_buf());
            if p.is_dir() {
                all.extend(tree(&p).into_iter().map(|q| p.strip_prefix(dir).unwrap().join(q)));
            }
        }
        all.sort();
        all
    }

    fn not_found(out: &str) -> bool {
        out.contains("Claude Code wasn't found on this Mac")
    }

    // AC20, AC26
    #[test]
    fn an_empty_home_gets_only_the_agents_skill() {
        let home = tempfile::tempdir().unwrap();
        let (code, out, err) = skill("setup", home.path(), None);
        assert_eq!((code, err.as_str()), (0, ""));
        let file = home.path().join(".agents/skills/myna/SKILL.md");
        assert_eq!(tree(home.path()), [".agents", ".agents/skills", ".agents/skills/myna", ".agents/skills/myna/SKILL.md"].map(PathBuf::from));
        assert_eq!(out.lines().next().unwrap(), file.display().to_string());
        assert!(not_found(&out) && out.lines().count() == 2, "{out}");
    }

    // AC21, AC26
    #[test]
    fn claude_code_gets_the_same_skill_when_its_folder_exists() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join(".claude")).unwrap();
        let (code, out, err) = skill("setup", home.path(), None);
        assert_eq!((code, err.as_str()), (0, ""));
        let (agents, claude) = (home.path().join(".agents/skills/myna/SKILL.md"), home.path().join(".claude/skills/myna/SKILL.md"));
        assert_eq!(std::fs::read(&agents).unwrap(), std::fs::read(&claude).unwrap());
        assert_eq!(out, format!("{}\n{}\n", agents.display(), claude.display()));
    }

    // AC21
    #[test]
    fn claude_config_dir_takes_the_place_of_dot_claude() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join(".claude")).unwrap();
        let other = home.path().join("claude-config");
        std::fs::create_dir(&other).unwrap();
        let (code, out, _) = skill("setup", home.path(), Some(&other));
        assert_eq!(code, 0);
        assert!(other.join("skills/myna/SKILL.md").is_file() && !home.path().join(".claude/skills").exists(), "{out}");
        // Set to a folder that doesn't exist: Claude Code isn't found, even with ~/.claude there.
        let gone = home.path().join("gone");
        let (code, out, _) = skill("setup", home.path(), Some(&gone));
        assert!(code == 0 && not_found(&out) && !gone.exists() && !home.path().join(".claude/skills").exists(), "{out}");
    }

    // trial-1 C2: a relative CLAUDE_CONFIG_DIR is Claude Code not found, even when that folder exists under the
    // current folder (`src`, as cargo runs tests from `src-tauri`). Nothing is written there.
    #[test]
    fn a_relative_claude_config_dir_is_not_found() {
        let home = tempfile::tempdir().unwrap();
        assert!(Path::new("src").is_dir());
        let (code, out, err) = skill("setup", home.path(), Some(Path::new("src")));
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(not_found(&out) && out.lines().count() == 2 && !Path::new("src/skills").exists(), "{out}");
    }

    // AC21
    #[test]
    fn no_claude_folder_is_made() {
        let home = tempfile::tempdir().unwrap();
        skill("setup", home.path(), None);
        assert!(!home.path().join(".claude").exists());
    }

    // AC22
    #[test]
    fn pi_and_hermes_get_no_folder_of_their_own() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".pi/agent")).unwrap();
        std::fs::create_dir(home.path().join(".hermes")).unwrap();
        assert_eq!(skill("setup", home.path(), None).0, 0);
        assert_eq!(tree(&home.path().join(".pi")), [PathBuf::from("agent")]);
        assert!(tree(&home.path().join(".hermes")).is_empty());
    }

    // AC23
    #[test]
    fn other_files_in_the_skills_folder_stay() {
        let home = tempfile::tempdir().unwrap();
        let skills = home.path().join(".agents/skills");
        std::fs::create_dir_all(skills.join("rex")).unwrap();
        std::fs::create_dir_all(skills.join("myna")).unwrap();
        std::fs::write(skills.join("rex/SKILL.md"), "rex's own").unwrap();
        std::fs::write(skills.join("myna/notes.txt"), "the user's notes").unwrap();
        assert_eq!(skill("setup", home.path(), None).0, 0);
        assert_eq!(std::fs::read_to_string(skills.join("rex/SKILL.md")).unwrap(), "rex's own");
        assert_eq!(std::fs::read_to_string(skills.join("myna/notes.txt")).unwrap(), "the user's notes");
    }

    // AC24
    #[test]
    fn a_second_run_replaces_the_skill_with_the_same_bytes() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join(".agents/skills/myna/SKILL.md");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "an older skill").unwrap();
        assert_eq!(skill("setup", home.path(), None).0, 0);
        let first = std::fs::read(&file).unwrap();
        assert_eq!(first, text(Path::new(BIN)).into_bytes());
        assert_eq!(skill("setup", home.path(), None).0, 0);
        assert_eq!(std::fs::read(&file).unwrap(), first);
    }

    // AC25
    #[test]
    fn the_skill_teaches_the_commands_and_names_the_binary() {
        let t = text(Path::new(BIN));
        assert!(t.starts_with("---\n"), "{t}");
        let front = t[4..].split("\n---\n").next().unwrap();
        assert!(front.lines().any(|l| l == "name: myna"), "{front}");
        let description = front.lines().find_map(|l| l.strip_prefix("description: ")).unwrap();
        assert!((1..=1024).contains(&description.len()) && !description.contains(['<', '>']) && !description.contains(": "), "{description}");
        for ab in &LIST {
            assert!(t.contains(&format!("`myna {}", ab.command)), "{}", ab.command);
        }
        assert!(t.contains("`myna help`"));
        assert!(t.contains(&format!("\"{BIN}\"")));
        assert!(t.contains("Never run `myna` with no command: that starts the Myna app."));
        assert!(t.contains("Reading meetings is turned off in Myna › Settings › Meeting notes."));
        assert!(!t.contains("myna://"));
    }

    // AC27: no data folder and no switch are read, so neither changes the result.
    #[test]
    fn setup_needs_no_data_folder_and_prints_no_meeting() {
        let home = tempfile::tempdir().unwrap();
        let (code, out, err) = skill("setup", home.path(), None);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.lines().all(|l| l.contains("SKILL.md") || not_found(l)), "{out}");
    }

    // AC28
    #[test]
    fn a_folder_that_fails_is_named_and_the_others_are_still_written() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join(".agents"), "a file").unwrap();
        std::fs::create_dir(home.path().join(".claude")).unwrap();
        let (code, out, err) = skill("setup", home.path(), None);
        assert_eq!(code, 1);
        assert!(err.contains(".agents/skills/myna/SKILL.md") && err.lines().count() == 1, "{err}");
        assert!(home.path().join(".claude/skills/myna/SKILL.md").is_file(), "{out}");
        assert_eq!(std::fs::read_to_string(home.path().join(".agents")).unwrap(), "a file");
    }

    // AC29
    #[test]
    fn anything_but_setup_says_how_and_writes_nothing() {
        let home = tempfile::tempdir().unwrap();
        for rest in ["", "remove", "setup --json", "setup now"] {
            assert_eq!(skill(rest, home.path(), None), (2, String::new(), "Run: myna skill setup\n".into()), "{rest}");
        }
        assert!(tree(home.path()).is_empty());
    }

    // The design's "no home folder": never a write relative to the folder the command was run in.
    #[test]
    fn no_home_folder_writes_nothing() {
        let (mut out, mut err) = (vec![], vec![]);
        let setup = ["setup".to_string()];
        assert_eq!(run(&setup, None, None, Path::new(BIN), &mut out, &mut err), 1);
        assert_eq!(run(&setup, Some(Path::new("")), None, Path::new(BIN), &mut out, &mut err), 1);
        assert!(out.is_empty() && String::from_utf8(err).unwrap().lines().count() == 2);
    }
}
