// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// The repo's formatter: rustfmt, then the file template. Run it with `./fmt`.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

mod imports;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode;
use std::process::Stdio;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use syn::Item;
use syn::spanned::Spanned;

use crate::imports::Group;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// The parts of a file, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    /// First, because a macro is only visible to the code after it, including submodules.
    Macros,
    Modules,
    Imports,
    Types,
    Traits,
    /// Also holds constants and free functions.
    Impls,
    /// Only the `#[cfg(test)]` module.
    Tests,
}

/// An item's source lines, with the comments that belong to it.
struct Chunk {
    section: Section,
    /// The block of imports that it belongs to, if it is one.
    group: Option<Group>,
    /// Position in the original file.
    index: usize,
    text: String,
    /// Whether a blank line came before it in the original file.
    spaced: bool,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

const AUTHOR: &str = "Sam Peterson";
const LICENSE: &str = "Licensed under the GNU General Public License v3.0; see LICENSE.";
const DESCRIPTION: &str = "// Description:\n";
const NO_DESCRIPTION: &str = "// TODO: briefly describe this file.\n";
/// The packages and workspaces to format, where their sources are, and where their builds go.
const PACKAGES: [(&str, &str, &str); 2] = [
    ("", "crates", "target"),
    ("tools/tidy", "src", "target/tidy"),
];
const EDITION: &str = "2024";
const WIDTH: usize = 80;

impl Section {
    const ALL: [Section; 7] = [
        Section::Macros,
        Section::Modules,
        Section::Imports,
        Section::Types,
        Section::Traits,
        Section::Impls,
        Section::Tests,
    ];

    fn of(item: &Item) -> Self {
        match item {
            Item::Macro(_) => Section::Macros,
            Item::Mod(module) if module.attrs.iter().any(is_cfg_test) => Section::Tests,
            Item::Mod(_) => Section::Modules,
            Item::Use(_) | Item::ExternCrate(_) => Section::Imports,
            Item::Struct(_) | Item::Enum(_) | Item::Union(_) | Item::Type(_) => Section::Types,
            Item::Trait(_) | Item::TraitAlias(_) => Section::Traits,
            _ => Section::Impls,
        }
    }

    fn banner(self) -> String {
        let rule = rule('-');
        format!("{rule}// {self:?}\n{rule}")
    }
}

/// The year in UTC, according to the system clock.
fn current_year() -> u64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is set before 1970");
    year_of(since_epoch.as_secs() / (24 * 60 * 60))
}

/// The year that is `days` days after the start of 1970.
fn year_of(mut days: u64) -> u64 {
    let mut year = 1970;
    loop {
        let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if is_leap { 366 } else { 365 };
        if days < length {
            return year;
        }
        days -= length;
        year += 1;
    }
}

fn is_cfg_test(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("cfg")
        && attr
            .parse_args::<syn::Path>()
            .is_ok_and(|path| path.is_ident("test"))
}

fn rule(char: char) -> String {
    format!("// {}\n", char.to_string().repeat(WIDTH - 3))
}

/// Splits off the header, returning its description and the rest of the file.
fn split_header(source: &str) -> (String, &str) {
    let rule = rule('=');
    let header = source
        .strip_prefix(&rule)
        .and_then(|rest| rest.split_once(&rule));
    let Some((header, rest)) = header else {
        return (NO_DESCRIPTION.to_string(), source);
    };

    let description = match header.split_once(DESCRIPTION) {
        Some((_, description)) => description.to_string(),
        // the label is missing, so whatever isn't the license must be the description
        None => header
            .split_inclusive('\n')
            .filter(|line| {
                line.trim_end() != "//"
                    && !line.starts_with("// Copyright")
                    && !line.starts_with("// Licensed")
            })
            .collect(),
    };
    if description.trim().is_empty() {
        (NO_DESCRIPTION.to_string(), rest)
    } else {
        (description, rest)
    }
}

/// Splits `source` into its inner attributes and its items.
fn split_items(source: &str) -> Result<(String, Vec<Chunk>), String> {
    let file = syn::parse_file(source).map_err(|err| err.to_string())?;
    let line_end = |at: usize| {
        source[at..]
            .find('\n')
            .map_or(source.len(), |len| at + len + 1)
    };

    let mut at = file
        .attrs
        .last()
        .map_or(0, |attr| line_end(attr.span().byte_range().end));
    let inner = source[..at].to_string();

    let mut chunks: Vec<Chunk> = vec![];
    for (index, item) in file.items.iter().enumerate() {
        let span = item.span().byte_range();
        let start = source[..span.start]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        let end = line_end(span.end);
        if start < at {
            return Err("two items share a line".to_string());
        }

        // comments directly above an item are its own; ones set apart by a blank line stay with what's above
        let between = &source[at..start];
        let own = between
            .rfind("\n\n")
            .map_or(0, |blank| blank + 2);
        let (above, own) = match chunks.last_mut() {
            Some(previous) => {
                previous
                    .text
                    .push_str(between[..own].trim_end_matches('\n'));
                if !previous.text.ends_with('\n') {
                    previous.text.push('\n');
                }
                (&between[..own], &between[own..])
            }
            None => ("", between.trim_start_matches('\n')),
        };
        let spaced = !above.is_empty() || between.starts_with('\n');

        chunks.push(Chunk {
            section: Section::of(item),
            group: match item {
                Item::Use(import) => Some(Group::of(import, &file.items)),
                _ => None,
            },
            index,
            text: format!("{}{}", own.trim_start_matches('\n'), &source[start..end]),
            spaced,
        });
        at = end;
    }

    // comments after the last item
    let rest = source[at..].trim_end();
    match chunks.last_mut() {
        Some(last) if !rest.is_empty() => last.text.push_str(&format!("{rest}\n")),
        _ => {}
    }
    Ok((inner, chunks))
}

/// Puts an already rustfmt'd file into the template.
fn apply_template(source: &str) -> Result<String, String> {
    let (description, rest) = split_header(source);
    let mut body = rest.to_string();
    for section in Section::ALL {
        body = body.replace(&section.banner(), "");
    }
    // what's left of a banner that was partly edited away
    body = body.replace(&rule('-'), "");
    let body = imports::flatten(&body)?;
    let (inner, mut chunks) = split_items(&body)?;
    // a stable sort, and rustfmt orders the imports within each group
    chunks.sort_by_key(|chunk| chunk.group);

    let mut content = inner;
    let year = current_year();
    let mut output = format!(
        "{0}// Copyright (C) {year} {AUTHOR}\n// {LICENSE}\n//\n{DESCRIPTION}{description}{0}",
        rule('=')
    );
    if !content.is_empty() {
        output.push_str(&format!("\n{content}"));
    }
    for section in Section::ALL {
        output.push_str(&format!("\n{}", section.banner()));
        let mut previous: Option<&Chunk> = None;
        for chunk in chunks
            .iter()
            .filter(|chunk| chunk.section == section)
        {
            let adjacent = previous.is_some_and(|previous| match chunk.group {
                Some(_) => chunk.group == previous.group,
                // items that were on adjacent lines stay that way
                None => !chunk.spaced && chunk.index == previous.index + 1,
            });
            if !adjacent {
                output.push('\n');
            }
            output.push_str(&chunk.text);
            content.push_str(&chunk.text);
            previous = Some(chunk);
        }
    }

    // reordering must never lose or change anything
    if sorted_lines(&content) != sorted_lines(&body) {
        return Err("the template would have changed the code".to_string());
    }
    Ok(output)
}

fn sorted_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines.sort_unstable();
    lines
}

fn rustfmt(source: &str, root: &Path) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", EDITION, "--config-path"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("can't run rustfmt: {err}"))?;

    // written from another thread, because rustfmt may fill its output pipe before reading everything
    let mut stdin = child.stdin.take().expect("piped");
    let input = source.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|err| err.to_string())?;
    let _ = writer.join();

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    String::from_utf8(output.stdout).map_err(|err| err.to_string())
}

fn format(source: &str, root: &Path) -> Result<String, String> {
    // first, so that every item starts on a line of its own
    let source = rustfmt(source, root)?;
    rustfmt(&apply_template(&source)?, root)
}

fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "rs")
        {
            files.push(path);
        }
    }
    Ok(())
}

fn run(root: &Path, mode: Option<&str>) -> Result<bool, String> {
    let check = match mode {
        None => false,
        Some("--check") => true,
        Some("--stdin") => {
            let mut source = String::new();
            std::io::stdin()
                .read_to_string(&mut source)
                .map_err(|err| err.to_string())?;
            print!("{}", format(&source, root)?);
            return Ok(true);
        }
        Some(other) => return Err(format!("unknown option {other}: use --check or --stdin")),
    };

    let mut ok = true;
    for (package, source_dir, target_dir) in PACKAGES {
        let package = root.join(package);
        let mut files = vec![];
        rust_files(&package.join(source_dir), &mut files)
            .map_err(|err| format!("{}: {err}", package.display()))?;
        files.sort();
        let mut failed = BTreeSet::new();

        for path in &files {
            if !format_file(path, &BTreeSet::new(), root, check) {
                failed.insert(path.clone());
            }
        }
        ok &= remove_unused_imports(&package, &root.join(target_dir), root, check, &failed);
        ok &= failed.is_empty();
    }
    Ok(ok)
}

/// Formats a file without the imports on the lines in `unused`. Returns false if that failed, or if
/// `check` is set and the file needs it.
fn format_file(path: &Path, unused: &BTreeSet<usize>, root: &Path, check: bool) -> bool {
    let name = relative(path, root);
    let result = fs::read_to_string(path)
        .map_err(|err| err.to_string())
        .and_then(|source| {
            let formatted = format(&imports::remove(&source, unused)?, root)?;
            if formatted == source {
                return Ok(true);
            }
            if check {
                println!("{name}");
                return Ok(false);
            }
            fs::write(path, formatted).map_err(|err| err.to_string())?;
            Ok(true)
        });
    result.unwrap_or_else(|err| {
        eprintln!("{name}: {err}");
        false
    })
}

/// Skips the files in `failed`, which have already been reported.
fn remove_unused_imports(
    package: &Path,
    target_dir: &Path,
    root: &Path,
    check: bool,
    failed: &BTreeSet<PathBuf>,
) -> bool {
    let mut previous = None;
    loop {
        let (mut unused, kept) = match imports::unused(package, target_dir) {
            Ok(result) => result,
            Err(err) => {
                let name = relative(package, root);
                eprintln!("note: didn't look for unused imports in {name}: {err}");
                return true;
            }
        };
        unused.retain(|path, _| !failed.contains(path));

        // removing a re-export can leave another import unused, so this repeats until nothing changes
        let mut ok = true;
        let done = check || unused.is_empty() || previous.as_ref() == Some(&unused);
        if check || !done {
            for (path, lines) in &unused {
                ok &= format_file(path, lines, root, check);
            }
        }
        if done || !ok {
            for path in kept {
                let name = relative(&path, root);
                eprintln!(
                    "note: kept unused imports in {name}: its tests may use them, but don't compile"
                );
            }
            return ok;
        }
        previous = Some(unused);
    }
}

fn relative(path: &Path, root: &Path) -> String {
    let path = path.strip_prefix(root).unwrap_or(path);
    if path.as_os_str().is_empty() {
        return "the compiler".to_string();
    }
    path.display().to_string()
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().unwrap_or(root);

    match run(&root, env::args().nth(1).as_deref()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod test;
