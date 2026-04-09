use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod render;

#[derive(Parser)]
#[command(name = "thru", about = "Local AI work state engine", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a sample workspace to explore thru (e.g. oauth-flow)
    Demo {
        /// Scenario name (e.g. oauth-flow)
        scenario: String,
    },

    /// Initialize a new task workspace
    Init {
        /// Task name (used as directory slug)
        task: String,
        /// Initial profile (e.g. coding, research, planning)
        #[arg(long)]
        profile: Option<String>,
    },

    /// Show canonical task state
    State {
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
    },

    /// List all tasks
    Tasks,

    /// Switch active task
    Switch {
        /// Task name to switch to
        task: String,
    },
    /// Set active task (alias of switch)
    Use {
        /// Task name to switch to
        task: String,
    },
    /// Show active task and profile status
    Status,
    /// Show detailed task memory statistics
    Stats {
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
    },

    /// Add a state item
    #[command(subcommand)]
    Add(AddCommand),

    /// Show operation log
    Log {
        /// Number of entries to show (default: all)
        #[arg(short, long)]
        last: Option<usize>,
    },
    /// Show task timeline from operation history
    Timeline {
        /// Number of entries to show (default: all)
        #[arg(short, long)]
        last: Option<usize>,
    },
    /// Show recent reasoning/memory updates
    Updates {
        /// Number of update entries to show
        #[arg(short, long)]
        last: Option<usize>,
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Require a specific updates JSON schema version (use with --json)
        #[arg(long, requires = "json")]
        schema_version: Option<String>,
    },
    /// Validate workspace/task integrity
    Doctor,
    /// Rewrite task state files to a supported schema version
    Migrate {
        /// Target state schema version (currently supports 1)
        #[arg(long)]
        to: Option<u32>,
    },
    /// Repair missing task artifacts and normalize persisted state
    Repair,

    /// Ingest a model response (file or stdin) into local state
    Ingest {
        /// Optional file path; if omitted, reads from stdin
        file: Option<String>,
        /// Response source label: claude, gpt, cursor, etc.
        #[arg(long, default_value = "unknown")]
        source: String,
    },
    /// Deterministic local continuation summary
    Continue {
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Require a specific continue JSON schema version (use with --json)
        #[arg(long, requires = "json")]
        schema_version: Option<String>,
        /// Scope continuation summary to changes since latest snapshot
        #[arg(long, default_value_t = false)]
        delta: bool,
        /// Use an explicit snapshot path as delta baseline (requires --delta)
        #[arg(long, requires = "delta")]
        against: Option<String>,
    },
    /// Show a reasoning graph view from canonical task memory
    Reasoning {
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Require a specific reasoning JSON schema version (use with --json)
        #[arg(long, requires = "json")]
        schema_version: Option<String>,
        /// Show only reasoning changes since last handoff
        #[arg(long, default_value_t = false)]
        delta: bool,
    },
    /// Benchmark local first-value UX flow
    BenchFlow,
    /// Emit consolidated quality assurance report
    QaReport {
        /// Emit machine-readable JSON
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Capture a pasted/typed response interactively and ingest it
    Capture {
        /// Response source label: claude, gpt, cursor, etc.
        source: String,
    },
    /// Ingest clipboard contents directly (macOS: pbpaste)
    Paste {
        /// Response source label: claude, gpt, cursor, etc.
        #[arg(long, default_value = "clipboard")]
        source: String,
    },
    /// Quick local loop: show handoff, then capture and ingest response
    Quick {
        /// Response source label for the pasted answer
        source: String,
        /// Target format (default: generic)
        #[arg(short, long, default_value = "generic")]
        target: String,
        /// Render style (compact, coding, research, planning)
        #[arg(long)]
        style: Option<String>,
        /// Emit minimal handoff frame
        #[arg(long, default_value_t = false)]
        minimal: bool,
    },

    /// Show candidate memory items
    Candidates {
        /// Show candidate IDs (for pin/drop/explain)
        #[arg(long, default_value_t = false)]
        ids: bool,
    },
    /// Explain provenance for a state item or candidate id
    Explain {
        /// Item id (`si_*` or `cand_*`)
        id: String,
    },
    /// Show imported responses
    Responses {
        /// Number of entries to show (default: all)
        #[arg(short, long)]
        last: Option<usize>,
    },

    /// Promote a candidate to canonical state
    Pin {
        /// Candidate ID to promote
        id: String,
    },

    /// Reject a candidate
    Drop {
        /// Candidate ID to reject
        id: String,
    },

    /// Export current state as portable JSON snapshot
    Snapshot {
        /// Also persist snapshot under .thru/tasks/<task>/snapshots/
        #[arg(long, default_value_t = false)]
        save: bool,
    },
    /// Show changes between latest saved snapshot and current state
    Diff {
        /// Compare against N-th most recent snapshot (1 = latest)
        #[arg(long)]
        last: Option<usize>,
        /// Compare against explicit snapshot file path
        #[arg(long, conflicts_with = "last")]
        against: Option<String>,
        /// Emit machine-readable JSON report
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Require a specific diff JSON schema version (use with --json)
        #[arg(long, requires = "json")]
        schema_version: Option<String>,
    },

    /// Print handoff frame for copy/paste into models/tools
    Handoff {
        /// Target format (default: generic)
        #[arg(short, long, default_value = "generic")]
        target: String,
        /// Render style (compact, coding, research, planning)
        #[arg(long)]
        style: Option<String>,
        /// Emit minimal compact handoff frame
        #[arg(long, default_value_t = false)]
        minimal: bool,
        /// Emit only changes since latest saved snapshot
        #[arg(long, default_value_t = false)]
        delta: bool,
        /// Emit machine-readable JSON (use with --delta for delta handoff JSON)
        #[arg(long, default_value_t = false)]
        json: bool,
    },

    /// Export portable reasoning context (alias of handoff). Use when switching tools.
    Export {
        /// Target format (default: generic)
        #[arg(short, long, default_value = "generic")]
        target: String,
        /// Render style (compact, coding, research, planning)
        #[arg(long)]
        style: Option<String>,
        /// Emit minimal compact handoff frame
        #[arg(long, default_value_t = false)]
        minimal: bool,
        /// Emit only changes since last handoff (recommended for switching tools)
        #[arg(long, default_value_t = false)]
        delta: bool,
        /// Emit machine-readable JSON (use with --delta for delta handoff JSON)
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Copy output to clipboard (macOS: pbcopy)
        #[arg(long, default_value_t = false)]
        copy: bool,
    },

    /// Run evaluation fixture replay and compare against expected outputs
    EvalFixture {
        /// Path to fixture directory (e.g. eval/fixtures/oauth-flow)
        fixture_path: String,
    },

    /// Render frame (compatibility alias of handoff)
    Render {
        /// Target format (default: generic)
        #[arg(short, long, default_value = "generic")]
        target: String,
        /// Render style (compact, coding, research, planning)
        #[arg(long)]
        style: Option<String>,
        /// Emit minimal compact handoff frame
        #[arg(long, default_value_t = false)]
        minimal: bool,
        /// Emit only changes since latest saved snapshot
        #[arg(long, default_value_t = false)]
        delta: bool,
        /// Emit machine-readable JSON (use with --delta for delta handoff JSON)
        #[arg(long, default_value_t = false)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum AddCommand {
    /// Add a goal
    Goal {
        /// Goal text
        text: String,
    },
    /// Add a constraint
    Constraint {
        /// Constraint text
        text: String,
    },
    /// Add a decision
    Decision {
        /// Decision text
        text: String,
    },
    /// Add an open question
    Question {
        /// Question text
        text: String,
    },
    /// Add a next step
    Next {
        /// Next step text
        text: String,
    },
    /// Add a risk
    Risk {
        /// Risk text
        text: String,
    },
    /// Add a custom typed state item
    Type {
        /// Registered or custom context type name (snake_case)
        kind: String,
        /// Item text
        text: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Demo { scenario } => commands::demo(&scenario),
        Command::Init { task, profile } => commands::init(&task, profile.as_deref()),
        Command::State { json } => commands::state(json),
        Command::Tasks => commands::tasks(),
        Command::Switch { task } => commands::switch(&task),
        Command::Use { task } => commands::switch(&task),
        Command::Status => commands::status(),
        Command::Stats { json } => commands::stats(json),
        Command::Add(sub) => match sub {
            AddCommand::Goal { text } => commands::add_item("goal", &text),
            AddCommand::Constraint { text } => commands::add_item("constraint", &text),
            AddCommand::Decision { text } => commands::add_item("decision", &text),
            AddCommand::Question { text } => commands::add_item("question", &text),
            AddCommand::Next { text } => commands::add_item("next_step", &text),
            AddCommand::Risk { text } => commands::add_item("risk", &text),
            AddCommand::Type { kind, text } => commands::add_item(&kind, &text),
        },
        Command::Log { last } => commands::log(last),
        Command::Timeline { last } => commands::timeline(last),
        Command::Updates {
            last,
            json,
            schema_version,
        } => commands::updates(last, json, schema_version.as_deref()),
        Command::Ingest { file, source } => commands::ingest(file.as_deref(), &source),
        Command::Capture { source } => commands::capture(&source),
        Command::Paste { source } => commands::paste(&source),
        Command::Quick {
            source,
            target,
            style,
            minimal,
        } => commands::quick(&source, &target, style.as_deref(), minimal),
        Command::Continue {
            json,
            schema_version,
            delta,
            against,
        } => commands::continue_summary(json, schema_version.as_deref(), delta, against.as_deref()),
        Command::Reasoning {
            json,
            schema_version,
            delta,
        } => commands::reasoning(json, schema_version.as_deref(), delta),
        Command::BenchFlow => commands::bench_flow(),
        Command::QaReport { json } => commands::qa_report(json),
        Command::Doctor => commands::doctor(),
        Command::Migrate { to } => commands::migrate(to),
        Command::Repair => commands::repair(),
        Command::Candidates { ids } => commands::candidates(ids),
        Command::Explain { id } => commands::explain(&id),
        Command::Responses { last } => commands::responses(last),
        Command::Pin { id } => commands::pin(&id),
        Command::Drop { id } => commands::drop_candidate(&id),
        Command::Snapshot { save } => commands::snapshot(save),
        Command::Diff {
            last,
            against,
            json,
            schema_version,
        } => commands::diff(last, against.as_deref(), json, schema_version.as_deref()),
        Command::Handoff {
            target,
            style,
            minimal,
            delta,
            json,
        } => commands::handoff(&target, style.as_deref(), minimal, delta, json),
        Command::Export {
            target,
            style,
            minimal,
            delta,
            json,
            copy,
        } => commands::export(&target, style.as_deref(), minimal, delta, json, copy),
        Command::EvalFixture { fixture_path } => commands::eval_fixture(&fixture_path),
        Command::Render {
            target,
            style,
            minimal,
            delta,
            json,
        } => commands::render(&target, style.as_deref(), minimal, delta, json),
    };

    if let Err(err) = result {
        if err.downcast_ref::<commands::SchemaMismatchError>().is_some()
            || err
                .downcast_ref::<commands::ReasoningSchemaMismatchError>()
                .is_some()
            || err
                .downcast_ref::<commands::UpdatesSchemaMismatchError>()
                .is_some()
            || err
                .downcast_ref::<commands::ContinueSchemaMismatchError>()
                .is_some()
        {
            eprintln!("{}", err);
            std::process::exit(2);
        }
        return Err(err);
    }

    Ok(())
}
