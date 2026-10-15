use crate::core::{EngineOutput, ScoutEngine, ScoutRuntime};
use crate::errors::ScoutResult;
use std::fs;
use std::process::{Command, Stdio};
use serde::Serialize;
use std::fs::OpenOptions;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct LocalDiagnosticEngine;

#[derive(Debug, Clone, Serialize)]
struct DiagnosticLocation {
    file: String,
    line: usize,
    column: usize,
    message: String,
}

#[derive(Debug, Serialize)]
struct DiagnosticTrailEntry {
    timestamp: u64,
    command: String,
    exit_code: Option<i32>,
    success: bool,
    findings: Vec<DiagnosticLocation>,
}

impl ScoutEngine for LocalDiagnosticEngine {
    fn name(&self) -> &'static str {
        "local-diagnose"
    }

    fn description(&self) -> &'static str {
        "Inspect the current project and local development environment"
    }

    fn run(
        &self,
        runtime: &mut ScoutRuntime,
    ) -> ScoutResult<EngineOutput> {
        self.run_with_command(runtime, None)
    }
}

impl LocalDiagnosticEngine {
        pub fn run_with_command(
        &self,
        runtime: &mut ScoutRuntime,
        command: Option<&str>,
    ) -> ScoutResult<EngineOutput> {
        self.run_local(runtime.project_root(), command)
    }

    pub fn run_local(
        &self,
        project_root: &std::path::Path,
        command: Option<&str>,
    ) -> ScoutResult<EngineOutput> {
        self.run_environment_scan(project_root);

        let command_succeeded = match command {
            Some(command) => {
                run_diagnostic_command(project_root, command)?
            }
            None => true,
        };

        if command_succeeded {
            Ok(EngineOutput::success(
                self.name(),
                "SCOUT completed the local diagnostic inspection.",
                1,
            ))
        } else {
            Ok(EngineOutput::failure(
                self.name(),
                "SCOUT detected a failure in the diagnostic command.",
                1,
            ))
        }
    }

    fn run_environment_scan(
    &self,
    root: &std::path::Path,
  ) {

        println!("SCOUT LOCAL DIAGNOSIS");
        println!("------------------------------");
        println!();

        println!("Project root:");
        println!("  {}", root.display());
        println!();

        println!("Project detection:");

        let manifests = [
            ("Node.js", "package.json"),
            ("Rust", "Cargo.toml"),
            ("Python", "pyproject.toml"),
            ("Python", "requirements.txt"),
            ("Flutter / Dart", "pubspec.yaml"),
            ("Java", "pom.xml"),
            ("Java / Gradle", "build.gradle"),
            ("Java / Gradle", "build.gradle.kts"),
        ];

        let mut detected = 0;

        for (project_type, manifest) in manifests {
            if root.join(manifest).is_file() {
                println!(
                    "  ✓ {} ({})",
                    project_type,
                    manifest
                );
                detected += 1;
            }
        }

        if detected == 0 {
            println!("  No recognized project manifest found.");
        }

        println!();
        println!("Installed toolchains:");

        check_command("node", &["--version"]);
        check_command("npm", &["--version"]);
        check_command("cargo", &["--version"]);
        check_command("python", &["--version"]);
        check_command("flutter", &["--version"]);
        check_command("git", &["--version"]);
        check_command("npx", &["--version"]);

        println!();

       
    }
}

fn run_diagnostic_command(
    project_root: &std::path::Path,
    command: &str,
) -> ScoutResult<bool> {
    let mut parts = command.split_whitespace();

    let program = parts
        .next()
        .ok_or_else(|| anyhow::anyhow!("Diagnostic command is empty."))?;

    let args: Vec<&str> = parts.collect();

    let output = Command::new(program)
        .args(&args)
        .current_dir(project_root)
        .output()
        .map_err(|error| {
            anyhow::anyhow!(
                "Failed to execute diagnostic command '{}': {}",
                command,
                error
            )
        })?;

    println!("Exit code:");
    println!(
        "  {}",
        output
            .status
            .code()
            .map(|code| code.to_string())
            .unwrap_or_else(|| "terminated".to_string())
    );
    println!();

    println!("STDOUT:");
    println!("------------------------------");

    let stdout =
        String::from_utf8_lossy(&output.stdout);

    if stdout.trim().is_empty() {
        println!("  <empty>");
    } else {
        println!("{}", stdout);
    }

    println!();

    println!("STDERR:");
    println!("------------------------------");

    let stderr =
        String::from_utf8_lossy(&output.stderr);

        let stderr_text = stderr.to_string();

    let findings = extract_rust_locations(&stderr_text);

        let entry = DiagnosticTrailEntry {
        timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        command: command.to_string(),
        exit_code: output.status.code(),
        success: output.status.success(),
        findings: findings.clone(),
    };

    let trail_dir = project_root.join(".diagnostics");

    fs::create_dir_all(&trail_dir)?;

    let trail_path = trail_dir.join("trail.jsonl");

    let serialized = serde_json::to_string(&entry)?;

    let mut trail_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&trail_path)?;

    writeln!(trail_file, "{}", serialized)?;

        let report = render_markdown_report(
        project_root,
        &entry,
    );

    let report_path = trail_dir.join("report.md");

    fs::write(&report_path, &report)?;

    match copy_to_clipboard(&report) {
    Ok(()) => {
        println!("Clipboard: report copied and ready to paste.");
    }
    Err(error) => {
        println!(
            "Clipboard: report saved, but copy failed: {}",
            error
        );
    }
}

    println!();
    println!("Markdown report saved:");
    println!("  {}", report_path.display());

    println!();
    println!("Diagnostic trail saved:");
    println!("  {}", trail_path.display());

        if !findings.is_empty() {
        println!();
        println!("SCOUT FINDINGS");
        println!("------------------------------");

        for finding in &findings {
            println!(
                "  File:   {}",
                finding.file
            );

            println!(
                "  Line:   {}",
                finding.line
            );

            println!(
                "  Column: {}",
                finding.column
            );

            println!(
                "  Message: {}",
                finding.message
            );

            print_source_context(
                project_root,
                finding,
            );

            println!();
        }
    }

    if stderr.trim().is_empty() {
        println!("  <empty>");
    } else {
        println!("{}", stderr);
    }

    println!();
    println!();

    Ok(output.status.success())
} 

fn render_markdown_report(
    project_root: &std::path::Path,
    entry: &DiagnosticTrailEntry,
) -> String {
    let mut report = String::new();

    report.push_str("# SCOUT Diagnostic Report\n\n");

    report.push_str(
        "Generated locally by SCOUT. Findings are based on captured command output; the root cause is not considered confirmed unless independently verified.\n\n"
    );

    report.push_str(&format!(
        "- **Command:** `{}`\n",
        entry.command
    ));

    report.push_str(&format!(
        "- **Result:** {}\n",
        if entry.success {
            "Passed"
        } else {
            "Failed"
        }
    ));

    report.push_str(&format!(
        "- **Exit code:** `{}`\n\n",
        entry.exit_code
            .map(|code| code.to_string())
            .unwrap_or_else(|| "unknown".to_string())
    ));

    report.push_str("## Findings\n\n");

    if entry.findings.is_empty() {
        report.push_str(
            "SCOUT did not detect a recognized source-code location in the captured compiler output.\n\n"
        );
    } else {
        for (index, finding) in entry.findings.iter().enumerate() {
            report.push_str(&format!(
                "### Finding {}\n\n",
                index + 1
            ));

            report.push_str(&format!(
                "**Location:** `{}:{}:{}`\n\n",
                finding.file,
                finding.line,
                finding.column
            ));

            report.push_str(&format!(
                "**Compiler message:** {}\n\n",
                finding.message
            ));

            let source_path =
                project_root.join(&finding.file);

            if let Ok(source) = fs::read_to_string(&source_path) {
                if let Some(source_line) = source
                    .lines()
                    .nth(finding.line.saturating_sub(1))
                {
                    report.push_str("**Source context:**\n\n");
                    report.push_str("```text\n");
                    report.push_str(&format!(
                        "{} | {}\n",
                        finding.line,
                        source_line
                    ));

                    report.push_str(&format!(
                        "  | {}^\n",
                        " ".repeat(
                            finding.column.saturating_sub(1)
                        )
                    ));

                    report.push_str("```\n\n");
                }
            }
        }
    }

    report.push_str("---\n\n");
    report.push_str(
        "Generated by [SCOUT](https://github.com/Scout-commits-dot/scout-the-diagnostic-pipeline)\n"
    );

    report
}

fn extract_rust_locations(
    stderr: &str,
) -> Vec<DiagnosticLocation> {
    let mut findings = Vec::new();
    let mut current_message =
        "Compiler diagnostic location".to_string();

    for line in stderr.lines() {
        let trimmed = line.trim();

        // Capture the actual compiler error heading.
        if let Some(message) = trimmed.strip_prefix("error: ") {
            current_message = message.to_string();
            continue;
        }

        // Capture errors that include a Rust error code.
        if trimmed.starts_with("error[") {
            if let Some((_, message)) = trimmed.split_once("]: ") {
                current_message = message.to_string();
            } else {
                current_message = trimmed.to_string();
            }

            continue;
        }

        // Process compiler source locations.
        if !trimmed.starts_with("--> ") {
            continue;
        }

        let location = trimmed.trim_start_matches("--> ");

        let mut parts = location.rsplitn(3, ':');

        let column_text = match parts.next() {
            Some(value) => value,
            None => continue,
        };

        let line_text = match parts.next() {
            Some(value) => value,
            None => continue,
        };

        let file = match parts.next() {
            Some(value) => value,
            None => continue,
        };

        let column = match column_text.parse::<usize>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        let line_number = match line_text.parse::<usize>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        findings.push(DiagnosticLocation {
            file: file.to_string(),
            line: line_number,
            column,
            message: current_message.clone(),
        });
    }

    findings
}

fn print_source_context(
    project_root: &std::path::Path,
    finding: &DiagnosticLocation,
) {
    let path = project_root.join(&finding.file);

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(_) => {
            println!("  Source: unable to read file.");
            return;
        }
    };

    let source_line = match source
        .lines()
        .nth(finding.line.saturating_sub(1))
    {
        Some(line) => line,
        None => {
            println!("  Source: line not available.");
            return;
        }
    };

    println!();
    println!("  Source:");

    println!(
        "  {}",
        source_line
    );

    let caret_position =
        finding.column.saturating_sub(1);

    let prefix =
        " ".repeat(caret_position);

    println!(
        "  {}{}^{}",
        prefix,
        "\x1b[31m",
        "\x1b[0m"
    );
}

fn copy_to_clipboard(text: &str) -> anyhow::Result<()> {
    use anyhow::Context;

    let mut child = Command::new("cmd")
        .args(["/C", "clip"])
        .stdin(Stdio::piped())
        .spawn()
        .context("Could not start the Windows clipboard utility")?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow::anyhow!("Clipboard stdin unavailable"))?;

    use std::io::Write;
    stdin.write_all(text.as_bytes())?;
    drop(stdin);

    let status = child.wait()?;

    if !status.success() {
        anyhow::bail!("Windows clipboard utility returned an error");
    }

    Ok(())
}

fn check_command(command: &str, args: &[&str]) {
    let result = if cfg!(windows)
        && matches!(command, "npm" | "npx" | "flutter")
    {
        Command::new("cmd")
            .args(["/C", command])
            .args(args)
            .output()
    } else {
        Command::new(command)
            .args(args)
            .output()
    };

    match result {
        Ok(output) => {
            let stdout =
                String::from_utf8_lossy(&output.stdout)
                    .trim()
                    .to_string();

            let stderr =
                String::from_utf8_lossy(&output.stderr)
                    .trim()
                    .to_string();

            let version = if !stdout.is_empty() {
                stdout
            } else {
                stderr
            };

            if output.status.success() && !version.is_empty() {
                println!(
                    "  ✓ {}: {}",
                    command,
                    first_line(&version)
                );
            } else {
                println!(
                    "  ! {}: command returned an error",
                    command
                );
            }
        }

        Err(_) => {
            println!("  - {}: not available", command);
        }
    }
}
fn first_line(value: &str) -> &str {
    value.lines().next().unwrap_or(value)
}