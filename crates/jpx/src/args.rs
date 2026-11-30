use clap::{ArgAction, Parser, ValueEnum, builder::styling};
use colored::Colorize;
use serde::Deserialize;
use std::path::PathBuf;

// Cargo-style help coloring
pub(crate) const STYLES: styling::Styles = styling::Styles::styled()
    .header(styling::AnsiColor::Green.on_default().bold())
    .usage(styling::AnsiColor::Green.on_default().bold())
    .literal(styling::AnsiColor::Cyan.on_default().bold())
    .placeholder(styling::AnsiColor::Cyan.on_default());

// =============================================================================
// Configuration File Support
// =============================================================================

/// Configuration file structure
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Config {
    /// Output settings
    verbose: Option<bool>,
    quiet: Option<bool>,
    strict: Option<bool>,
    raw: Option<bool>,
    compact: Option<bool>,
    /// Color mode (auto, always, never)
    color: Option<String>,
}

/// Get the path to the config file
fn get_config_path() -> Option<PathBuf> {
    // Check JPX_CONFIG environment variable first
    if let Ok(path) = std::env::var("JPX_CONFIG") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    // Check ~/.config/jpx/config.toml (XDG style)
    if let Some(config_dir) = dirs::config_dir() {
        let path = config_dir.join("jpx").join("config.toml");
        if path.exists() {
            return Some(path);
        }
    }

    // Check ~/.jpxrc (traditional style)
    if let Some(home_dir) = dirs::home_dir() {
        let path = home_dir.join(".jpxrc");
        if path.exists() {
            return Some(path);
        }
    }

    None
}

/// Load configuration from file
pub(crate) fn load_config() -> impl ConfigDefaults {
    let Some(path) = get_config_path() else {
        return Config::default();
    };

    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return Config::default(),
    };

    match toml::from_str(&content) {
        Ok(config) => config,
        Err(e) => {
            eprintln!(
                "{}: Failed to parse config file {}: {}",
                "warning".yellow(),
                path.display(),
                e
            );
            Config::default()
        }
    }
}

pub(crate) trait ConfigDefaults {
    fn apply_defaults(&self, args: &mut Args);
}

impl ConfigDefaults for Config {
    fn apply_defaults(&self, args: &mut Args) {
        if !args.verbose && self.verbose == Some(true) {
            args.verbose = true;
        }
        if !args.quiet && self.quiet == Some(true) {
            args.quiet = true;
        }
        if !args.strict && self.strict == Some(true) {
            args.strict = true;
        }
        if !args.raw && self.raw == Some(true) {
            args.raw = true;
        }
        if !args.compact && self.compact == Some(true) {
            args.compact = true;
        }
        // Color: only applies when the user did not pass --color (still Auto).
        if matches!(args.color, ColorMode::Auto)
            && let Some(c) = &self.color
        {
            args.color = match c.to_lowercase().as_str() {
                "always" => ColorMode::Always,
                "never" => ColorMode::Never,
                _ => ColorMode::Auto,
            };
        }
    }
}

/// Check if an environment variable is set to a "truthy" value
fn env_is_true(var: &str) -> bool {
    std::env::var(var)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
}

/// Apply environment variable defaults to args
/// CLI args take precedence over env vars (if CLI flag is set, don't override)
pub(crate) fn apply_env_defaults(args: &mut Args) {
    if !args.verbose && env_is_true("JPX_VERBOSE") {
        args.verbose = true;
    }
    if !args.quiet && env_is_true("JPX_QUIET") {
        args.quiet = true;
    }
    if !args.strict && env_is_true("JPX_STRICT") {
        args.strict = true;
    }
    if !args.raw && env_is_true("JPX_RAW") {
        args.raw = true;
    }
    if !args.compact && env_is_true("JPX_COMPACT") {
        args.compact = true;
    }
}

/// Color output mode
#[derive(Debug, Clone, Copy, ValueEnum, Default)]
pub(crate) enum ColorMode {
    /// Automatically detect if output is a terminal
    #[default]
    Auto,
    /// Always use colors
    Always,
    /// Never use colors
    Never,
}

/// Table output style.
#[derive(Debug, Clone, Copy, ValueEnum, Default)]
pub(crate) enum TableStyle {
    /// Rounded Unicode box-drawing characters.
    #[default]
    Unicode,
    /// ASCII characters only.
    Ascii,
    /// GitHub-flavored Markdown table.
    Markdown,
    /// No borders.
    Plain,
    /// Rounded Unicode corners.
    Rounded,
    /// Sharp Unicode corners.
    Sharp,
    /// Modern Unicode style.
    Modern,
}

impl TableStyle {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Unicode => "unicode",
            Self::Ascii => "ascii",
            Self::Markdown => "markdown",
            Self::Plain => "plain",
            Self::Rounded => "rounded",
            Self::Sharp => "sharp",
            Self::Modern => "modern",
        }
    }
}

/// JMESPath CLI with extended functions
///
/// A command-line tool for querying JSON data using JMESPath expressions
/// with 470+ additional functions beyond the standard specification.
/// Query, input, and output flags that cannot be combined with `--skills` or
/// `--plugin`, which do no query work.
const AGENT_EXCLUSIVE: [&str; 58] = [
    "expressions",
    "positional_expressions",
    "query_file",
    "query_name",
    "list_queries",
    "check_queries",
    "arg",
    "argjson",
    "file",
    "per_file",
    "raw",
    "join_output",
    "indent",
    "tab",
    "sort_keys",
    "yaml",
    "toml_output",
    "csv_output",
    "tsv_output",
    "lines_output",
    "table",
    "columns",
    "table_style",
    "null_input",
    "slurp",
    "raw_input",
    "stream",
    "unbuffered",
    "color",
    "output",
    "exit_status",
    "quiet",
    "verbose",
    "strict",
    "completions",
    "list_functions",
    "cheatsheet",
    "list_category",
    "describe",
    "search",
    "similar",
    "diff",
    "patch",
    "merge",
    "explain",
    "debug",
    "repl",
    "no_history",
    "demo",
    "stats",
    "schema",
    "cache",
    "from",
    "paths",
    "types",
    "values",
    "bench",
    "warmup",
];

/// `--plugin` actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum PluginAction {
    Install,
    Uninstall,
    Status,
}

/// Hosts managed by `--plugin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Default)]
pub(crate) enum PluginHost {
    #[default]
    Both,
    Claude,
    Codex,
}

#[derive(Parser, Debug)]
#[command(name = "jpx")]
#[command(version, about, long_about = None)]
#[command(styles = STYLES)]
#[command(disable_help_flag = true)]
#[command(
    after_help = "Use --help for examples and detailed documentation\nAgents: jpx --skills for offline instructions; jpx --skills <topic> for an installable SKILL.md;\n        jpx --plugin install to add the jpx plugin to Claude Code and Codex"
)]
#[command(after_long_help = concat!(
    "Agents: jpx --skills for offline instructions; jpx --skills <topic> for an installable SKILL.md;\n        jpx --plugin install to add the jpx plugin to Claude Code and Codex\n\n",
    "GETTING STARTED:\n",
    "  JMESPath basics (work everywhere):\n",
    "    .field          Access object field       {\"name\": \"jo\"} | jpx 'name' -> \"jo\"\n",
    "    [*]             Iterate arrays            [{\"a\":1},{\"a\":2}] | jpx '[*].a' -> [1,2]\n",
    "    [?expr]         Filter arrays             [1,2,3] | jpx '[?@ > `1`]' -> [2,3]\n",
    "\n",
    "  Essential standard functions:\n",
    "    length(@)       Array/string/object size\n",
    "    sort(@)         Sort arrays\n",
    "    keys(@)         Object keys\n",
    "    values(@)       Object values\n",
    "    contains(@, x)  Check if array/string contains value\n",
    "    join(', ', @)   Join array into string\n",
    "\n",
    "  Popular extensions:\n",
    "    sum(@), avg(@), min(@), max(@)     Math on arrays\n",
    "    unique(@), flatten(@), first(@)   Array manipulation\n",
    "    now(), format_date(ts, fmt)       Date/time\n",
    "    split(s, delim), upper(s)         String processing\n",
    "\n",
    "EXAMPLES:\n",
    "  Basic query:\n",
    "    echo '{\"name\": \"alice\"}' | jpx 'name'\n",
    "\n",
    "  Using extension functions:\n",
    "    echo '[1, 2, 3]' | jpx 'sum(@)'\n",
    "    echo '{\"ts\": \"2024-01-15\"}' | jpx \"format_date(parse_date(ts), '%B %d, %Y')\"\n",
    "    jpx -n 'now()'\n",
    "\n",
    "  Pipeline (multiple expressions chained):\n",
    "    cat data.json | jpx 'items[*].name' 'sort(@)' 'first(@)'\n",
    "    cat data.json | jpx -e 'items[*].name' -e 'sort(@)'\n",
    "\n",
    "  Output formats:\n",
    "    jpx -t 'users[*]' < data.json       # Table format\n",
    "    jpx --csv 'users[*]' < data.json    # CSV output\n",
    "    jpx -y 'config' < data.json         # YAML output\n",
    "\n",
    "  Discovery:\n",
    "    jpx --cheatsheet                    # One-page quick reference\n",
    "    jpx --list-functions                # List all 490+ functions\n",
    "    jpx --search date                   # Find date-related functions\n",
    "    jpx --describe format_date          # Function documentation\n",
    "\n",
    "ENVIRONMENT VARIABLES:\n",
    "  JPX_VERBOSE=1     Enable verbose mode\n",
    "  JPX_QUIET=1       Enable quiet mode\n",
    "  JPX_STRICT=1      Disable extension functions\n",
    "  JPX_RAW=1         Output raw strings\n",
    "  JPX_COMPACT=1     Compact JSON output\n",
    "  JPX_CONFIG=PATH   Custom config file path\n",
    "\n",
    "CONFIG FILES:\n",
    "  ~/.config/jpx/config.toml  or  ~/.jpxrc\n",
    "\n",
    "Version: ", env!("CARGO_PKG_VERSION"),
    "\nDocumentation: https://joshrotenberg.github.io/jpx/"
))]
pub(crate) struct Args {
    /// Print help (use --help for more detail)
    #[arg(short = 'h', action = ArgAction::HelpShort, global = true)]
    help_short: (),

    /// Print detailed help with examples
    #[arg(long = "help", action = ArgAction::HelpLong, global = true)]
    help_long: (),

    /// Read embedded agent instructions without loading input or configuration
    #[arg(
        long,
        value_name = "TOPIC",
        num_args = 0..=2,
        conflicts_with_all = AGENT_EXCLUSIVE,
        help = "Read offline agent instructions (index, topic, or search <query>)",
        long_help = "Print the embedded index, or a complete SKILL.md for a topic\n\
            (pipelines, query-libraries, shell-quoting, output-tables, debugging-queries,\n\
            large-documents).\n\
            --skills search <query> lists topics whose name or description mentions a query word, best match first.\n\
            No stdin, files, configuration, or network access is needed.\n\
            Use --json for pretty JSON or -c for compact JSON; otherwise prints Markdown.\n\
            Query/execution and other output flags cannot be combined with --skills."
    )]
    #[cfg_attr(feature = "parquet", arg(conflicts_with = "parquet_output"))]
    pub(crate) skills: Option<Vec<String>>,

    /// Pretty JSON for embedded skills only
    #[arg(
        long,
        help = "Pretty JSON for --skills or --plugin (use -c for compact JSON)",
        long_help = "Output --skills or --plugin as pretty JSON, or compact JSON if -c is also set.\n\
            Otherwise remove --json: ordinary queries already output JSON by default."
    )]
    pub(crate) json: bool,

    /// Install, remove, or inspect the jpx agent plugin
    #[arg(
        long,
        value_enum,
        value_name = "ACTION",
        conflicts_with_all = AGENT_EXCLUSIVE,
        conflicts_with = "skills",
        help = "Install, uninstall, or check the jpx plugin for Claude Code and Codex",
        long_help = "Manage the jpx agent plugin: a routing skill that points agents at --skills.\n\
            install    Write the package and a local marketplace (jpx-local), then register\n\
                       them with each host's CLI. Re-run from a new binary to refresh it.\n\
            uninstall  Remove the host registrations and the managed files.\n\
            status     Show the installed package version and each host's registration.\n\
            Package directory: $XDG_DATA_HOME/jpx, or ~/.local/share/jpx.\n\
            Each host command is stopped after 180s; set JPX_PLUGIN_TIMEOUT (seconds) to change it.\n\
            Use --json for a JSON report (-c for compact). jpx must stay on PATH."
    )]
    #[cfg_attr(feature = "parquet", arg(conflicts_with = "parquet_output"))]
    pub(crate) plugin: Option<PluginAction>,

    /// Hosts for --plugin
    #[arg(long, value_enum, default_value_t = PluginHost::Both, requires = "plugin",
        help = "Hosts for --plugin; with both, hosts whose CLI is missing are skipped")]
    pub(crate) host: PluginHost,

    /// Preview --plugin without writing files or running host commands
    #[arg(
        long,
        requires = "plugin",
        help = "Preview --plugin install/uninstall without writing files or running hosts"
    )]
    pub(crate) dry_run: bool,

    /// Package directory for --plugin
    #[arg(
        long,
        value_name = "DIR",
        requires = "plugin",
        help = "Package directory for --plugin (default: $XDG_DATA_HOME/jpx or ~/.local/share/jpx)"
    )]
    pub(crate) install_dir: Option<std::path::PathBuf>,

    /// Claude Code executable for --plugin
    #[arg(
        long,
        value_name = "PATH",
        requires = "plugin",
        help = "Claude Code executable for --plugin (default: claude on PATH)"
    )]
    pub(crate) claude_bin: Option<std::path::PathBuf>,

    /// Codex executable for --plugin
    #[arg(
        long,
        value_name = "PATH",
        requires = "plugin",
        help = "Codex executable for --plugin (default: codex on PATH)"
    )]
    pub(crate) codex_bin: Option<std::path::PathBuf>,

    /// JMESPath expression(s) to evaluate
    #[arg(
        short = 'e',
        long = "expression",
        conflicts_with = "query_file",
        help = "JMESPath expression(s) to evaluate",
        long_help = "JMESPath expression(s) to evaluate. Multiple -e flags are chained as a pipeline,\nwhere each expression receives the output of the previous one."
    )]
    pub(crate) expressions: Vec<String>,

    /// Expression(s) as positional args
    #[arg(conflicts_with = "expressions")]
    pub(crate) positional_expressions: Vec<String>,

    /// Read expression from file
    #[arg(
        short = 'Q',
        long = "query-file",
        conflicts_with = "expressions",
        help = "Read expression from file or query library (.jpx)",
        long_help = "Read JMESPath expression from a file. Supports:\n\
            - Plain text files with a single expression\n\
            - Query libraries (.jpx) with named queries\n\n\
            For .jpx files, use colon syntax or --query:\n  \
            jpx -Q queries.jpx:my-query data.json\n  \
            jpx -Q queries.jpx --query my-query data.json\n\n\
            Query library format:\n  \
            -- :name active-users\n  \
            -- :desc Optional description\n  \
            users[?active].{name: name, email: email}\n\n\
            Expressions may span multiple lines; the next -- :name starts a new query."
    )]
    pub(crate) query_file: Option<String>,

    /// Named query to run from a .jpx query library
    #[arg(
        long = "query",
        value_name = "NAME",
        requires = "query_file",
        help = "Named query to run from .jpx file",
        long_help = "Specify which named query to run from a .jpx query library.\n\
            Can also use colon syntax: -Q file.jpx:query-name"
    )]
    pub(crate) query_name: Option<String>,

    /// List available queries in a .jpx file
    #[arg(
        long = "list-queries",
        help = "List queries in a .jpx file",
        long_help = "List all named queries available in a .jpx query library file."
    )]
    pub(crate) list_queries: bool,

    /// Validate queries without running
    #[arg(
        long = "check",
        help = "Validate query file without running",
        long_help = "Validate all queries in a .jpx file without executing them: each must parse,\n\
            and every function it calls must exist (standard functions only with --strict).\n\
            Useful for CI/CD pipelines. Exit code 0 if all valid, 1 if errors."
    )]
    pub(crate) check_queries: bool,

    /// Bind a string variable for use in expressions
    #[arg(
        long = "arg",
        value_name = "NAME VALUE",
        num_args = 2,
        action = clap::ArgAction::Append,
        help = "Bind a string variable: --arg name value",
        long_help = "Bind a string variable for use in expressions as $name.\nThe value is always treated as a string.\n\n\
            Example: jpx --arg name Alice '[?name == $name]' data.json"
    )]
    pub(crate) arg: Vec<String>,

    /// Bind a JSON variable for use in expressions
    #[arg(
        long = "argjson",
        value_name = "NAME VALUE",
        num_args = 2,
        action = clap::ArgAction::Append,
        help = "Bind a JSON variable: --argjson name '{\"key\":1}'",
        long_help = "Bind a JSON variable for use in expressions as $name.\nThe value is parsed as JSON (numbers, booleans, arrays, objects, etc.).\n\n\
            Example: jpx --argjson threshold 42 '[?score > $threshold]' data.json"
    )]
    pub(crate) argjson: Vec<String>,

    /// Input JSON file(s)
    #[arg(
        short,
        long,
        action = clap::ArgAction::Append,
        help = "Input JSON file",
        long_help = "Input file to read JSON from. Repeat with --per-file to process multiple files.\nIf not provided, reads from stdin. Supports any valid JSON file.\n\n\
            The file can also be passed as a trailing positional argument:\n  \
            jpx 'users[*].name' data.json\n\n\
            When the last positional argument is an existing file, it is used as input\n\
            instead of being treated as an expression."
    )]
    pub(crate) file: Vec<String>,

    /// Evaluate once per input file
    #[arg(
        long = "per-file",
        conflicts_with_all = [
            "stream",
            "null_input",
            "repl",
            "demo",
            "diff",
            "patch",
            "merge",
            "stats",
            "paths",
            "bench",
            "explain",
            "list_queries",
            "check_queries"
        ],
        help = "Evaluate once per input file",
        long_help = "Evaluate the expression independently for each input file. Repeat -f/--file,\n\
            or use trailing file paths (unambiguous with -Q/--query-file). Shells expand globs.\n\
            Results form one outer array; combine with -l/--lines for one result per file.\n\
            Each evaluation can reference the input path through the $file binding."
    )]
    pub(crate) per_file: bool,

    /// Output raw strings without quotes
    #[arg(
        short = 'r',
        long,
        help = "Output raw strings without quotes",
        long_help = "Output raw strings without JSON quotes. Useful for piping string results\nto other commands. Can also be set with JPX_RAW=1 environment variable."
    )]
    pub(crate) raw: bool,

    /// Like --raw but without trailing newlines
    #[arg(
        short = 'j',
        long = "join-output",
        help = "Raw output without trailing newlines",
        long_help = "Join output mode - like --raw but without a trailing newline after each output.\nUseful for building shell variables, URL-safe strings, or output for xargs -0."
    )]
    pub(crate) join_output: bool,

    /// Compact JSON output
    #[arg(
        short,
        long,
        help = "Compact JSON output (no pretty-printing)",
        long_help = "Compact output without pretty-printing or indentation.\nCan also be set with JPX_COMPACT=1 environment variable."
    )]
    pub(crate) compact: bool,

    /// Number of spaces for indentation
    #[arg(
        long,
        value_name = "N",
        conflicts_with_all = ["compact", "tab"],
        value_parser = clap::value_parser!(u8).range(0..=8),
        help = "Set indentation to N spaces (0-8)",
        long_help = "Set the number of spaces for indentation in pretty-printed output.\nValid range: 0-8. Default is 2 spaces. Use 0 for no indentation\n(but still with newlines, unlike --compact)."
    )]
    pub(crate) indent: Option<u8>,

    /// Use tabs for indentation
    #[arg(
        long,
        conflicts_with_all = ["compact", "indent"],
        help = "Use tab characters for indentation"
    )]
    pub(crate) tab: bool,

    /// Sort object keys in output
    #[arg(
        short = 'S',
        long = "sort-keys",
        help = "Sort object keys alphabetically in output"
    )]
    pub(crate) sort_keys: bool,

    /// Output as YAML
    #[arg(short = 'y', long, conflicts_with_all = ["toml_output", "csv_output", "tsv_output", "lines_output"])]
    pub(crate) yaml: bool,

    /// Output as TOML
    #[arg(long = "toml", conflicts_with_all = ["yaml", "csv_output", "tsv_output", "lines_output"])]
    pub(crate) toml_output: bool,

    /// Output as CSV
    #[arg(long = "csv", conflicts_with_all = ["yaml", "toml_output", "tsv_output", "lines_output"],
          help = "Output as CSV",
          long_help = "Output as CSV (comma-separated values). Best for arrays of objects.\nNested structures are flattened with dot notation.")]
    pub(crate) csv_output: bool,

    /// Output as TSV
    #[arg(long = "tsv", conflicts_with_all = ["yaml", "toml_output", "csv_output", "lines_output"],
          help = "Output as TSV",
          long_help = "Output as TSV (tab-separated values). Best for arrays of objects.\nNested structures are flattened with dot notation.")]
    pub(crate) tsv_output: bool,

    /// Output one value per line
    #[arg(short = 'l', long = "lines", conflicts_with_all = ["yaml", "toml_output", "csv_output", "tsv_output", "table"],
          help = "Output one JSON value per line",
          long_help = "Output one JSON value per line (NDJSON/JSON Lines format).\nUseful for streaming or piping array results to other tools.\nWith -r/--raw, string elements print without JSON quotes, for shell loops.")]
    pub(crate) lines_output: bool,

    /// Output as formatted table
    #[arg(short = 't', long, conflicts_with_all = ["yaml", "toml_output", "csv_output", "tsv_output", "lines_output"],
          help = "Output as formatted table",
          long_help = "Output as a formatted table. Best for arrays of objects.\nUse --table-style to change its appearance.")]
    pub(crate) table: bool,

    /// Select and order tabular output columns
    #[arg(
        long,
        value_name = "NAMES",
        help = "Select and order table/CSV/TSV columns",
        long_help = "Comma-separated columns for --table, --csv, or --tsv output.\n\
            Names use the same dot notation as flattened nested fields. Missing columns\n\
            produce empty cells; fields not listed are omitted. Explicit order takes\n\
            precedence over -S/--sort-keys."
    )]
    pub(crate) columns: Option<String>,

    /// Table style
    #[arg(
        long,
        value_name = "STYLE",
        default_value = "unicode",
        value_enum,
        requires = "table",
        help = "Table style",
        long_help = "Table style for --table output:\n  unicode   Rounded box-drawing characters (default)\n  ascii     ASCII characters only\n  markdown  GitHub-flavored markdown\n  plain     No borders\n  rounded   Rounded Unicode corners\n  sharp     Sharp Unicode corners\n  modern    Modern Unicode style"
    )]
    pub(crate) table_style: TableStyle,

    /// Output as Parquet file (requires --output)
    #[cfg(feature = "parquet")]
    #[arg(
        long = "parquet",
        conflicts_with_all = ["yaml", "toml_output", "csv_output", "tsv_output", "lines_output", "table", "stream"],
        requires = "output",
        help = "Output as Parquet file",
        long_help = "Output as Parquet file. Requires --output to specify the file path.\nBest for arrays of objects. Uses Snappy compression."
    )]
    pub(crate) parquet_output: bool,

    /// Use null as input
    #[arg(
        short = 'n',
        long,
        help = "Use null as input (don't read stdin)",
        long_help = "Null input mode - use null as the input value instead of reading from stdin.\nUseful for expressions that don't need input, like: jpx -n 'now()'"
    )]
    pub(crate) null_input: bool,

    /// Slurp multiple inputs into array
    #[arg(
        short = 's',
        long,
        conflicts_with = "stream",
        help = "Slurp multiple JSON values into array",
        long_help = "Slurp mode - read multiple JSON values from input and combine them into\na single array. Useful for processing multiple JSON objects."
    )]
    pub(crate) slurp: bool,

    /// Read input as raw text lines, not JSON
    #[arg(
        short = 'R',
        long = "raw-input",
        conflicts_with_all = ["stream", "null_input"],
        help = "Read input as raw text lines, not JSON",
        long_help = "Raw input mode - read each line as a JSON string rather than parsing as JSON.\nCombined with --slurp, reads the entire input as an array of strings.\nUseful for processing log files, CSV data, and other non-JSON text."
    )]
    pub(crate) raw_input: bool,

    /// Process input line by line
    #[arg(long, visible_alias = "each", conflicts_with_all = ["slurp", "null_input", "table", "yaml", "toml_output", "lines_output"],
          help = "Process input line by line (NDJSON)",
          long_help = "Stream mode - process input line by line (for NDJSON/JSON Lines).\nEach line is parsed and evaluated independently with constant memory usage.\nSupports --csv and --tsv output (headers derived from first result).")]
    pub(crate) stream: bool,

    /// Flush output after each record in streaming mode
    #[arg(long, help = "Flush output after each record in streaming mode")]
    pub(crate) unbuffered: bool,

    /// Color output mode
    #[arg(long, value_enum, default_value = "auto")]
    pub(crate) color: ColorMode,

    /// Output file
    #[arg(
        short = 'o',
        long,
        help = "Write output to file",
        long_help = "Write output to a file instead of stdout."
    )]
    pub(crate) output: Option<String>,

    /// Set exit status based on result
    #[arg(
        short = 'x',
        long = "exit-status",
        help = "Exit with 1 if result is false or null",
        long_help = "Exit status mode - set the process exit code based on the result value.\nExits with 0 if the result is truthy (non-null, non-false),\nexits with 1 if the result is false or null.\nUseful for shell scripting conditionals."
    )]
    pub(crate) exit_status: bool,

    /// Suppress errors and warnings
    #[arg(
        short = 'q',
        long,
        help = "Suppress errors and warnings",
        long_help = "Quiet mode - suppress errors and warnings.\nCan also be set with JPX_QUIET=1 environment variable."
    )]
    pub(crate) quiet: bool,

    /// Show expression details and timing
    #[arg(
        short = 'v',
        long,
        help = "Show expression details and timing",
        long_help = "Verbose mode - show expression details, input info, and timing.\nCan also be set with JPX_VERBOSE=1 environment variable."
    )]
    pub(crate) verbose: bool,

    /// Disable extension functions
    #[arg(
        long,
        help = "Use only standard JMESPath functions",
        long_help = "Strict mode - only use standard JMESPath functions (no extensions).\nCan also be set with JPX_STRICT=1 environment variable."
    )]
    pub(crate) strict: bool,

    /// Generate shell completions
    #[arg(
        long,
        value_name = "SHELL",
        help = "Generate shell completions",
        long_help = "Generate shell completion script for the specified shell.\nSupported: bash, zsh, fish, powershell, elvish"
    )]
    pub(crate) completions: Option<clap_complete::Shell>,

    /// List all functions
    #[arg(
        long,
        help = "List all available functions",
        long_help = "List all available extension functions organized by category.\nUse --list-category for a specific category or --describe for details."
    )]
    pub(crate) list_functions: bool,

    /// Print a one-page quick reference
    #[arg(
        long,
        help = "Print a one-page cheatsheet of syntax and common functions",
        long_help = "Print a concise quick reference covering JMESPath syntax, common\npatterns, and a sampling of functions by category. For the full list use\n--list-functions; for details on one function use --describe."
    )]
    pub(crate) cheatsheet: bool,

    /// List functions in category
    #[arg(
        long,
        value_name = "CATEGORY",
        help = "List functions in a category",
        long_help = "List functions in a specific category. Categories include:\narray, datetime, math, string, hash, encoding, object, and more."
    )]
    pub(crate) list_category: Option<String>,

    /// Show function details
    #[arg(
        long,
        value_name = "FUNCTION",
        help = "Show detailed info for a function",
        long_help = "Show detailed information about a specific function including\nsignature, description, and usage examples."
    )]
    pub(crate) describe: Option<String>,

    /// Search for functions
    #[arg(
        long,
        value_name = "QUERY",
        help = "Search functions by name, keywords, or task",
        long_help = "Search functions by name, description, or category, ranked by relevance.\n\
            A query can be a name (count_by, or \"count by\"), a keyword (hash), or a task\n\
            in words (\"remove duplicates\"). Close misspellings of a name also match."
    )]
    pub(crate) search: Option<String>,

    /// Find similar functions
    #[arg(
        long,
        value_name = "FUNCTION",
        help = "Find functions similar to another",
        long_help = "Find functions similar to the specified function based on category,\nsignature, and description keywords."
    )]
    pub(crate) similar: Option<String>,

    /// Generate JSON Patch from two files
    #[arg(long, num_args = 2, value_names = ["SOURCE", "TARGET"],
          help = "Generate JSON Patch from two files",
          long_help = "Generate JSON Patch (RFC 6902) that transforms SOURCE into TARGET.\nOutput can be used with --patch to apply changes.")]
    pub(crate) diff: Option<Vec<String>>,

    /// Apply JSON Patch
    #[arg(
        long,
        value_name = "PATCH_FILE",
        help = "Apply JSON Patch (RFC 6902)",
        long_help = "Apply JSON Patch (RFC 6902) to a document.\nReads document from -f or stdin, applies patch operations from file."
    )]
    pub(crate) patch: Option<String>,

    /// Apply JSON Merge Patch
    #[arg(
        long,
        value_name = "MERGE_FILE",
        help = "Apply JSON Merge Patch (RFC 7396)",
        long_help = "Apply JSON Merge Patch (RFC 7396) to a document.\nReads document from -f or stdin, merges with patch from file."
    )]
    pub(crate) merge: Option<String>,

    /// Show expression AST
    #[arg(
        long,
        help = "Show how expression is parsed (AST)",
        long_help = "Explain how an expression is parsed by showing the Abstract Syntax Tree.\nUseful for understanding complex expressions and debugging."
    )]
    pub(crate) explain: bool,

    /// Show diagnostic info
    #[arg(
        long,
        help = "Show diagnostic information",
        long_help = "Show diagnostic information for troubleshooting including\nenvironment variables, effective settings, and input info."
    )]
    pub(crate) debug: bool,

    /// Start interactive REPL
    #[arg(
        long,
        help = "Start interactive REPL mode",
        long_help = "Start interactive REPL (Read-Eval-Print Loop) mode.\nSupports history, tab completion, and multi-line editing."
    )]
    pub(crate) repl: bool,

    /// Disable persistent REPL history
    #[arg(
        long,
        help = "Disable REPL history loading and saving",
        long_help = "Run the REPL without loading, recording, or saving command history.\nUseful for ephemeral and automated sessions."
    )]
    pub(crate) no_history: bool,

    /// Load demo dataset
    #[arg(
        long,
        value_name = "NAME",
        help = "Load a demo dataset for REPL",
        long_help = concat!("Load a demo dataset when starting REPL mode.\nAvailable: ", env!("JPX_DEMO_NAMES"))
    )]
    pub(crate) demo: Option<String>,

    /// Save the input to the jpx cache
    #[arg(
        long,
        conflicts_with_all = [
            "from", "null_input", "per_file", "stream", "repl", "demo", "diff", "patch",
            "merge", "list_queries", "check_queries", "explain",
        ],
        help = "Save the input to the jpx cache and print its handle",
        long_help = "Save the parsed input as one JSON document in the jpx cache, with its schema,\n\
            under a handle derived from its content. With no expression and no --schema,\n\
            --stats or --paths, print only the handle. Otherwise report the handle on\n\
            stderr and continue with the cached document as input.\n\
            Query it later with --from <HANDLE> instead of re-running the command.\n\
            Cache directory: $JPX_CACHE_DIR, else $XDG_CACHE_HOME/jpx, else ~/.cache/jpx.\n\
            Entries unused for 7 days are removed, and the cache is kept under 1 GiB."
    )]
    pub(crate) cache: bool,

    /// Read input from a cached document
    #[arg(
        long,
        value_name = "HANDLE",
        conflicts_with_all = [
            "file", "null_input", "slurp", "raw_input", "stream", "per_file", "repl", "demo",
        ],
        help = "Read input from a document saved with --cache (handle or 4+ digit prefix)",
        long_help = "Use the document saved under HANDLE by --cache as input, instead of stdin or\n\
            -f. A unique prefix of at least 4 digits is enough. Works with expressions,\n\
            --schema, --stats, --paths and output flags."
    )]
    pub(crate) from: Option<String>,

    /// List cached documents
    #[arg(
        long,
        conflicts_with_all = AGENT_EXCLUSIVE,
        conflicts_with_all = ["skills", "plugin", "cache_clean"],
        help = "List documents in the jpx cache: handle, size, last use, path"
    )]
    pub(crate) cache_list: bool,

    /// Remove every cached document
    #[arg(
        long,
        conflicts_with_all = AGENT_EXCLUSIVE,
        conflicts_with_all = ["skills", "plugin"],
        help = "Remove every document from the jpx cache"
    )]
    pub(crate) cache_clean: bool,

    /// Print the merged JSON Schema of the input or result
    #[arg(
        long,
        conflicts_with_all = [
            "stats", "paths", "explain", "bench", "diff", "patch", "merge", "repl", "demo",
            "csv_output", "tsv_output", "table", "columns", "lines_output",
            "list_queries", "check_queries",
        ],
        help = "Print the JSON Schema of the input, or of the expression's result",
        long_help = "Print a JSON Schema describing the input, or the result of the expression,\n\
            instead of the data. Every array element is merged: objects list all properties\n\
            seen, with required naming keys present in every one, and mixed types become a\n\
            type array. An object with more than 20 distinct keys of one value type, such as\n\
            a map of IDs or feature names, is described by additionalProperties and a few\n\
            example keys instead of listing every key. With --stream, one schema is merged across all lines; with\n\
            --per-file, across all files. Output flags such as -c, -y and -o still apply.\n\
            Read the schema of a large document first, then query only the fields you need."
    )]
    #[cfg_attr(feature = "parquet", arg(conflicts_with = "parquet_output"))]
    pub(crate) schema: bool,

    /// Show input statistics
    #[arg(
        long,
        help = "Show statistics about the input or the expression result",
        long_help = "Show statistics about the input JSON data, or the result of the expression,\n\
            including type, size, depth, and field analysis for arrays of objects.\n\
            NDJSON needs --slurp (-s)."
    )]
    pub(crate) stats: bool,

    /// List all JSON paths
    #[arg(
        long,
        help = "List all paths in the input or the expression result",
        long_help = "List all paths in the input JSON document, or in the result of the expression.\n\
            Use --types and --values for additional details, and --distinct to list each\n\
            path once. NDJSON needs --slurp (-s)."
    )]
    pub(crate) paths: bool,

    /// Show types with paths
    #[arg(long, requires = "paths")]
    pub(crate) types: bool,

    /// List each path once, with array indices as [] and map keys as *
    #[arg(
        long,
        requires = "paths",
        long_help = "With --paths, list each path once, in first-seen order: array indices become\n\
            [] (packages[].name instead of one line per package), and the keys of an object\n\
            that --schema describes as a map become * (packages[].features.*). --types shows\n\
            the schema types at each path, such as null|string; --values shows the first value."
    )]
    pub(crate) distinct: bool,

    /// Show values with paths
    #[arg(long, requires = "paths")]
    pub(crate) values: bool,

    /// Benchmark expression
    #[arg(long, value_name = "ITERATIONS", default_missing_value = "100", num_args = 0..=1,
          help = "Benchmark expression performance",
          long_help = "Benchmark expression performance over multiple iterations.\nShows statistics including mean, median, p95, p99, and throughput.")]
    pub(crate) bench: Option<u32>,

    /// Warmup iterations for benchmark
    #[arg(
        long,
        value_name = "COUNT",
        default_value = "5",
        requires = "bench",
        help = "Warmup iterations before benchmarking"
    )]
    pub(crate) warmup: u32,
}

/// Create a configured runtime and registry from engine config.
/// If strict is true, extension functions are not applied to the runtime.
pub(crate) fn create_configured_runtime(
    engine_config: &jpx_engine::config::EngineConfig,
    strict: bool,
) -> (jpx_engine::Runtime, jpx_engine::FunctionRegistry) {
    let effective_strict = strict || engine_config.is_strict();
    jpx_engine::config::build_runtime_from_config(&engine_config.functions, effective_strict)
}
