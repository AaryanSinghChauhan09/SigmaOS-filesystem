#![forbid(unsafe_code)]

//! sigmaos-filesystem — filesystem journal CLI.
//!
//! Commands:
//!   append <journal> <txn> <op> [args] [--commit]
//!   replay <journal>                      decode + replay, print report
//!   records <journal>                     list decoded records

use sigmaos_filesystem::{encode_record, replay, FsOp, JournalRecord, JournalStore, OpPayload};
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: sigmaos-filesystem <command> [args]");
    eprintln!("  append <journal> <txn> create <path> [dir] [--commit]");
    eprintln!("  append <journal> <txn> unlink <path> [--commit]");
    eprintln!("  append <journal> <txn> rename <from> <to> [--commit]");
    eprintln!("  append <journal> <txn> write <path> <offset> <len> [--commit]");
    eprintln!("  append <journal> <txn> meta <path> <key> <value> [--commit]");
    eprintln!("  replay <journal>     decode and replay records");
    eprintln!("  records <journal>    list decoded records");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args.first().map(String::as_str) {
        Some("append") => cmd_append(&args[1..]),
        Some("replay") => cmd_replay(&args[1..]),
        Some("records") => cmd_records(&args[1..]),
        Some(other) => {
            eprintln!("unknown command: {other}");
            usage();
        }
        None => usage(),
    }
}

fn parse_op(args: &[String]) -> Option<(OpPayload, bool)> {
    let commit = args.last().map(|s| s == "--commit").unwrap_or(false);
    let args: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|s| *s != "--commit")
        .collect();
    let p = |i: usize| args.get(i).map(PathBuf::from);
    let op = match *args.first()? {
        "create" => OpPayload::Create {
            path: p(1)?,
            is_dir: args.get(2) == Some(&"dir"),
        },
        "unlink" => OpPayload::Unlink { path: p(1)? },
        "rename" => OpPayload::Rename {
            from: p(1)?,
            to: p(2)?,
        },
        "write" => OpPayload::Write {
            path: p(1)?,
            offset: args.get(2)?.parse().ok()?,
            len: args.get(3)?.parse().ok()?,
        },
        "meta" => OpPayload::SetMeta {
            path: p(1)?,
            key: args.get(2)?.to_string(),
            value: args.get(3)?.to_string(),
        },
        _ => return None,
    };
    Some((op, commit))
}

fn cmd_append(args: &[String]) -> ExitCode {
    let (Some(journal), Some(txn_s)) = (args.first(), args.get(1)) else {
        usage()
    };
    let txn: u64 = match txn_s.parse() {
        Ok(v) => v,
        Err(_) => usage(),
    };
    let Some((op, commit)) = parse_op(&args[2..]) else {
        usage();
    };
    let mut store = match JournalStore::open(journal) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {journal}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let rec = JournalRecord {
        txn,
        op: FsOp { op },
        commit,
    };
    match store.append(&encode_record(&rec)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn open_store(path: &str) -> Result<JournalStore, String> {
    JournalStore::open(path).map_err(|e| format!("{path}: {e}"))
}

fn cmd_replay(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else { usage() };
    let mut store = match open_store(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match store.records() {
        Ok(recs) => {
            let (state, report) = replay(&recs);
            println!("{report}");
            println!("entries: {}", state.entries.len());
            for e in state.entries.iter().take(20) {
                println!("  {}", e.display());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_records(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else { usage() };
    let mut store = match open_store(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match store.records() {
        Ok(recs) => {
            for r in recs {
                println!("txn={} commit={} {:?}", r.txn, r.commit, r.op.op);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
