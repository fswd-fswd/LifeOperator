//! A single SpaceSession for a human operator or a stream of session statements.
use lo_lang::{execute_session_with_space, SpaceSession};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;

fn display(s: &SpaceSession, names: &[String]) {
    let f = &s.space.fibers[&s.fiber];
    println!(
        "t={}ms  live={}  formed={}  delivered={}  stale={}  pending={}",
        f.clock_ms,
        f.relays.live(),
        f.relays.formed(),
        f.relays.delivered,
        f.relays.stale,
        f.pending_messages.len()
    );
    let mut values = Vec::new();
    for (name, &id) in &s.cells {
        if !names.is_empty() && !names.contains(name) {
            continue;
        }
        if let Ok(v) = s.space.read_cell(s.root_caller, s.fiber, id) {
            values.push(format!("{name}={v}"));
        }
    }
    println!("{}", values.join("  "));
}

fn statement(line: &str) -> Result<String, String> {
    let fields: Vec<_> = line.split_whitespace().collect();
    match fields.as_slice() {
        [":call", act, arg]
            if arg.parse::<i64>().is_ok()
                && act.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
        {
            Ok(format!("invoke_act {act} by root arg = {arg}"))
        }
        [cmd, ..] if cmd.starts_with(':') => {
            Err("use :call <act> <integer>, :cells, :acts or :quit".into())
        }
        _ => Ok(line.into()),
    }
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let Some((file, watch)) = args.split_first() else {
        return Err("usage: lifeop live <session.lo or package> [public cells to watch...]".into());
    };
    let path = Path::new(file);
    let base = if path.is_dir() {
        Some(path)
    } else {
        path.parent()
    };
    let (mut session, report) = execute_session_with_space(path)?;
    for name in watch {
        if !session.cells.contains_key(name) {
            return Err(format!("unknown public cell `{name}`"));
        }
    }
    println!(
        "{} loaded, {} checks passed",
        report.session_name, report.assertions_passed
    );
    println!("Enter a session statement, :call <act> <integer>, :cells, :acts or :quit");
    display(&session, watch);
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut lines = stdin.lock().lines();
    loop {
        if interactive {
            print!("lo> ");
            io::stdout().flush().map_err(|e| e.to_string())?;
        }
        let Some(line) = lines.next() else { break };
        let input = line.map_err(|e| e.to_string())?;
        let line = input.trim();
        match line {
            "" => continue,
            ":quit" => break,
            ":cells" => {
                display(&session, &[]);
                continue;
            }
            ":acts" => {
                println!(
                    "{}",
                    session
                        .act_ports
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("  ")
                );
                continue;
            }
            _ => {}
        }
        let result = statement(line).and_then(|body| {
            let src = format!("session {} {{ {body}\n}}", report.session_name);
            session.execute_session_str(&src, base)
        });
        if let Err(err) = result {
            if !interactive {
                return Err(err);
            }
            eprintln!("{err}");
        }
        display(&session, watch);
    }
    Ok(())
}
