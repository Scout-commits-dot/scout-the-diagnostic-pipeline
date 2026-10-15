mod cli;
mod config;
mod core;
mod engines;
mod errors;
mod logging;
mod connectors;

use anyhow::Result;
use clap::Parser;
use std::env;
use std::path::PathBuf;

use cli::{Cli, Commands};
use config::ScoutConfig;
use core::{DiagnosticEngine, ScoutEngine, ScoutRuntime};

fn main() -> Result<()> {
    logging::initialize();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init => init_scout(),
        Commands::Status => status_scout(),
        Commands::Version => version_scout(),

        Commands::Intercept => run_engine(engines::InterceptEngine),
        Commands::Diagnose { local, command } => run_diagnose(local, command),
        Commands::Meta { token } => run_meta(token),
        Commands::GitHub {
            owner,
            repo,
            issue,
            observe_comment,
            comment,
            open,
            token,
        } => run_github(owner, repo, issue, observe_comment, comment, open, token),
        Commands::Inspect { id } => run_inspect(id),
        Commands::Audit => run_engine(engines::AuditEngine),
        Commands::Evidence => run_engine(engines::EvidenceEngine),
        Commands::Opportunity => run_engine(engines::OpportunityEngine),
        Commands::Action => run_engine(engines::ActionEngine),
        Commands::Delivery => run_engine(engines::DeliveryEngine),
        Commands::Ledger => run_engine(engines::LedgerEngine),
        Commands::Sandbox => run_engine(engines::SandboxEngine),
        Commands::Link => run_engine(engines::LinkEngine),
        Commands::Forge => run_engine(engines::ForgeEngine),
    }
}

fn run_diagnose(
    local: bool,
    command: Option<String>,
) -> Result<()> {
    if !local {
        return run_engine(DiagnosticEngine);
    }

    let root = project_root()?;

    println!("SCOUT local diagnosis");
    println!("------------------------------");
    println!("{}", engines::LocalDiagnosticEngine.description());
    println!("Project: {}", root.display());
    println!();

    let output =
        engines::LocalDiagnosticEngine.run_local(
            &root,
            command.as_deref(),
        )?;

    println!(
        "Status:  {}",
        if output.success {
            "success"
        } else {
            "failure"
        }
    );

    println!("Message: {}", output.message);
    println!("Events:  {}", output.events_created);

    Ok(())
}


fn run_engine<E: ScoutEngine>(engine: E) -> Result<()> {
    let root = project_root()?;

    if !core::is_initialized(&root) {
        println!("SCOUT is not initialized in this directory.");
        println!();
        println!("Run:");
        println!("  scout init");

        return Ok(());
    }

    let mut runtime = ScoutRuntime::open(&root)?;

    println!("SCOUT {}", engine.name());
    println!("------------------------------");
    println!("{}", engine.description());
    println!();

    let output = engine.run(&mut runtime)?;

    println!(
    "Status:  {}",
    if output.success {
        "success"
    } else {
        "failure"
    }
);
    println!("Message: {}", output.message);
    println!("Events:  {}", output.events_created);

    Ok(())
}

fn run_inspect(id: Option<String>) -> Result<()> {
    let root = project_root()?;

    if !core::is_initialized(&root) {
        println!("SCOUT is not initialized in this directory.");
        println!();
        println!("Run:");
        println!("  scout init");

        return Ok(());
    }

    let mut runtime = ScoutRuntime::open(&root)?;

    println!("SCOUT inspect");
    println!("------------------------------");
    println!("{}", engines::InspectEngine.description());
    println!();

    let output = engines::InspectEngine.run_with_id(&mut runtime, id)?;

    println!(
    "Status:  {}",
    if output.success {
        "success"
    } else {
        "failure"
    }
);

println!("Message: {}", output.message);
println!("Events:  {}", output.events_created);

    Ok(())
}

fn project_root() -> Result<PathBuf> {
    env::current_dir().map_err(Into::into)
}

fn init_scout() -> Result<()> {
    let root = project_root()?;

    if core::is_initialized(&root) {
        println!("SCOUT is already initialized in this directory.");
        return Ok(());
    }

    let scout_dir = core::initialize_runtime(&root)?;

    let config_path = ScoutConfig::create_default(&scout_dir)?;

    println!("SCOUT initialized successfully.");
    println!();
    println!("Project: {}", root.display());
    println!("Runtime: {}", scout_dir.display());
    println!("Config:  {}", config_path.display());

    Ok(())
}

fn status_scout() -> Result<()> {
    let root = project_root()?;

    println!("SCOUT STATUS");
    println!("------------");
    println!("Project: {}", root.display());

    if !core::is_initialized(&root) {
        println!("Status:  NOT INITIALIZED");
        println!();
        println!("Run:");
        println!("  scout init");

        return Ok(());
    }

    println!("Status:  INITIALIZED");

    let scout_dir = core::scout_directory(&root);

    println!("Runtime: {}", scout_dir.display());

    match ScoutConfig::load(&scout_dir) {
        Ok(config) => {
            println!("Config:  loaded");
            println!("Version: {}", config.version);
        }

        Err(_) => {
            println!("Config:  unavailable");
        }
    }

    Ok(())
}

fn version_scout() -> Result<()> {
    println!("SCOUT {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}

fn run_meta(token: Option<String>) -> Result<()> {
    println!("SCOUT meta");
    println!("------------------------------");
    println!("Meta Ads connector");
    println!();

    let token = match token {
        Some(token) => token,
        None => {
            println!("No Meta access token provided.");
            println!();
            println!("Usage:");
            println!("  scout meta --token <META_ACCESS_TOKEN>");

            return Ok(());
        }
    };

    let connector = connectors::MetaConnector::new(token);

    println!("Connector: {}", connector.name());
    println!("Validating access token with Meta Graph API...");
    println!();

    match connector.validate() {
        Ok(_) => {
            println!("Status:  connected");
            println!("Message: Meta access token successfully validated.");
        }

        Err(error) => {
            println!("Status:  not connected");
            println!("Message: {}", error);
        }
    }

    Ok(())
}

fn run_github(
    owner: String,
    repo: String,
    issue: Option<u64>,
    observe_comment: Option<u64>,
    comment: Option<String>,
    open: bool,
    token: Option<String>,
) -> Result<()> {
    println!("SCOUT github");
    println!("------------------------------");
    println!("GitHub read-only connector");
    println!();

    let connector = connectors::GitHubConnector::new(token)?;

    println!("Connector: {}", connector.name());
    println!("Repository: {}/{}", owner, repo);
    println!(
        "Authentication: {}",
        if connector.is_authenticated() {
            "authenticated"
        } else {
            "public / unauthenticated"
        }
    );
    println!();

        if comment.is_some() {
        let issue_number = issue.ok_or_else(|| {
            anyhow::anyhow!(
                "--comment requires --issue <issue-number>."
            )
        })?;

        println!("SCOUT GitHub commenting");
        println!("Repository: {}/{}", owner, repo);
        println!("Issue: #{}", issue_number);
        println!();

        let github_issue =
            connector.get_issue(&owner, &repo, issue_number)?;

        let mut runtime = ScoutRuntime::open(".")?;

        let scout_event =
            match runtime
                .event_store()
                .find_by_source_url(&github_issue.html_url)?
            {
                Some(existing_event) => existing_event,

                None => {
                    let new_event =
                        connector.issue_to_event(&github_issue);

                    runtime.event_store().append(&new_event)?;

                    new_event
                }
            };

        let existing_recognition =
            runtime
                .recognition_store()
                .find_by_event_id(&scout_event.id)?;

        if existing_recognition.is_none() {
            let mut recognition =
                crate::core::Recognition::new(
                    scout_event.id.clone(),
                );

            recognition.platform =
                scout_event.platform.clone();

            recognition.developer_username =
                scout_event.author_username.clone();

            recognition.developer_url =
                scout_event.author_url.clone();

            recognition.scout_username =
                Some("Scout-commits-dot".to_string());

            recognition.interaction_type =
                crate::core::RecognitionInteractionType::PublicComment;

            runtime.create_recognition(&recognition)?;
        }

        let diagnosis =
    match runtime
        .event_store()
        .find_diagnosis_by_event_id(&scout_event.id)?
    {
        Some(existing_diagnosis) => existing_diagnosis,

        None => {
            let new_diagnosis =
                crate::core::diagnostic::engine::diagnose_event(
                    &scout_event,
                )
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "SCOUT could not generate a diagnosis for this issue."
                    )
                })?;

            runtime.add_diagnosis(new_diagnosis.clone())?;

            new_diagnosis
        }
    };

let comment_body =
    crate::core::diagnostic::report::diagnosis_to_markdown(
        &diagnosis,
        &scout_event,
    );

let created_comment =
    connector.create_issue_comment(
        &owner,
        &repo,
        issue_number,
        &comment_body,
    )?;

        println!("Comment posted successfully.");
        println!("Comment ID: {}", created_comment.id);
        println!("Comment URL: {}", created_comment.html_url);
        println!();

        println!(
            "Recognition interaction: PublicComment"
        );

        println!(
            "Use --observe-comment {} to observe engagement.",
            created_comment.id
        );

        return Ok(());
    }

    if let Some(comment_id) = observe_comment {
    let issue_number = issue.ok_or_else(|| {
        anyhow::anyhow!(
            "--observe-comment requires --issue <issue-number>."
        )
    })?;

    println!();
    println!("SCOUT GitHub observation");
    println!("Repository: {}/{}", owner, repo);
    println!("Issue: #{}", issue_number);
    println!("SCOUT comment ID: {}", comment_id);

    let github_issue =
    connector.get_issue(&owner, &repo, issue_number)?;

    let runtime = ScoutRuntime::open(".")?;

    let event =
        match runtime
            .event_store()
            .find_by_source_url(&github_issue.html_url)?
        {
        Some(existing_event) => existing_event,

        None => {
            let new_event =
                connector.issue_to_event(&github_issue);

            runtime.event_store().append(&new_event)?;

            new_event
        }
    };

    let recognition =
        runtime
            .recognition_store()
            .find_by_event_id(&event.id)?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No recognition record exists for event {}.",
                    event.id
                )
            })?;

    let original_reporter =
        github_issue.user.login.clone();

    let scout_username = recognition
        .scout_username
        .clone()
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Recognition record does not contain scout_username."
            )
        })?;

    let engagements =
        connector.observe_scout_comment(
            &owner,
            &repo,
            issue_number,
            comment_id,
            &recognition.id,
            &event.id,
            &original_reporter,
            &scout_username,
        )?;

    let recorded =
        runtime.record_recognition_engagements(&engagements)?;

    println!();
    println!("Observed engagements: {}", engagements.len());
    println!("Recorded engagements: {}", recorded);

    for engagement in engagements {
        println!();
        println!(
            "  Type: {:?}",
            engagement.engagement_type
        );

        println!(
            "  Actor: {}",
            engagement
                .actor_username
                .unwrap_or_else(|| "unknown".to_string())
        );

        println!(
            "  Role: {:?}",
            engagement.actor_role
        );

        if let Some(url) = engagement.evidence_url {
            println!("  Evidence: {}", url);
        }
    }

    return Ok(());
}

    if open {
        println!("Reading currently open GitHub issues...");
        println!();

        let issues = connector.list_open_issues(&owner, &repo)?;

        println!("OPEN GITHUB ISSUES");
        println!("------------------------------");
        println!();

        if issues.is_empty() {
            println!("No open issues found.");
            return Ok(());
        }

        for github_issue in issues {
            println!("#{} — {}", github_issue.number, github_issue.title);
            println!(
                "Author:     {}",
                github_issue.user.login
            );
            println!(
                "Author URL: {}",
                github_issue.user.html_url.as_deref().unwrap_or("unknown")
            );
            println!("URL:        {}", github_issue.html_url);
            println!(
                "Comments:   {}",
                github_issue.comments.unwrap_or(0)
            );

            println!("Problem:");
            println!(
                "{}",
                github_issue
                    .body
                    .as_deref()
                    .unwrap_or("[No issue body provided]")
            );

            println!();
            println!("------------------------------");
            println!();
        }

        return Ok(());
    }

    let issue_number = match issue {
        Some(issue_number) => issue_number,
        None => {
            println!("No issue number provided.");
            println!();
            println!("Usage:");
            println!(
                "  cargo run -- git-hub --owner OWNER --repo REPOSITORY --issue NUMBER"
            );
            println!(
                "  cargo run -- git-hub --owner OWNER --repo REPOSITORY --open"
            );

            return Ok(());
        }
    };

    println!("Issue:      #{}", issue_number);
    println!();
    println!("Reading real GitHub issue...");
    println!();

    match connector.get_issue(&owner, &repo, issue_number) {
        Ok(github_issue) => {
            println!("Status:  connected");
            let scout_event = connector.issue_to_event(&github_issue);

            let runtime = ScoutRuntime::open(".")?;
            let already_exists = runtime
                .event_store()
                .read_all()?
                .iter()
                .any(|event| event.source_url == scout_event.source_url);

            if !already_exists {
               runtime.event_store().append(&scout_event)?;
               println!("Event:       persisted");
            } else {
                println!("Event:       already exists");
            }

                        let mut recognition =
                crate::core::Recognition::new(
                    scout_event.id.clone(),
                );

            recognition.platform =
                scout_event.platform.clone();

            recognition.developer_username =
                scout_event.author_username.clone();

            recognition.developer_url =
                scout_event.author_url.clone();

            recognition.scout_username =
                Some("Scout-commits-dot".to_string());

            recognition.opportunity_id = None;

            let recognition_created =
                runtime.create_recognition(&recognition)?;

            if recognition_created {
                println!("Recognition: opportunity created");
            } else {
                println!("Recognition: already exists");
            }

            println!();
            println!("SCOUT EVENT");
            println!("------------------------------");
            println!("Event ID:       {}", scout_event.id);
            println!("Event Type:     {:?}", scout_event.event_type);
            println!("Event Source:   {:?}", scout_event.source);
            println!("Platform:       {:?}", scout_event.platform);
            println!("Author:         {:?}", scout_event.author_username);
            println!("Author URL:     {:?}", scout_event.author_url);
            println!("Source URL:     {:?}", scout_event.source_url);
            println!("Resource:       {:?}", scout_event.resource);
            println!("Resource Type:  {:?}", scout_event.resource_type);
            println!("Confidence:     {}", scout_event.confidence);
            println!();
            println!("Signal / Problem:");
            println!(
                "{}",
                scout_event
                   .signal
                   .as_deref()
                   .unwrap_or("[No signal]")
          );
          println!();

            println!();
            println!("GITHUB ISSUE");
            println!("------------------------------");
            println!("Repository: {}/{}", owner, repo);
            println!("Issue:      #{}", github_issue.number);
            println!("Title:      {}", github_issue.title);
            println!(
                "State:      {}",
                github_issue.state.as_deref().unwrap_or("unknown")
            );
            println!("Author:     {}", github_issue.user.login);
            println!(
                "Author URL: {}",
                github_issue
                    .user
                    .html_url
                    .as_deref()
                    .unwrap_or("unknown")
            );
            println!("URL:        {}", github_issue.html_url);
            println!(
                "Comments:   {}",
                github_issue.comments.unwrap_or(0)
            );
            println!();

            println!("PROBLEM");
            println!("------------------------------");
            println!(
                "{}",
                github_issue
                    .body
                    .as_deref()
                    .unwrap_or("[No issue body provided]")
            );
            println!();

            if github_issue.pull_request.is_some() {
                println!("Type:       Pull Request");
            } else {
                println!("Type:       Issue");
            }
        }

        Err(error) => {
            println!("Status:  not connected");
            println!("Message: {}", error);
        }
    }

    Ok(())
}