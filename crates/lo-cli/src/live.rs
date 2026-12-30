//! A single SpaceSession for a human operator or a stream of session statements.
use lo_lang::{execute_session_with_space, SpaceSession};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;

const HELP: &str = "Enter a session statement, :load <session.lo>, :watch [cells...], :call <act> <integer>, :why <field> <source> <label> <target>, :checks, :cells, :acts or :quit";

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

fn why(s: &SpaceSession, line: &str) -> Result<String, String> {
    let parts: Vec<_> = line.split_whitespace().collect();
    let [":why", name, x, p, y] = parts.as_slice() else {
        return Err("use :why <field> <source> <label> <target>".into());
    };
    let cell = s
        .cells
        .get(*name)
        .ok_or_else(|| format!("unknown field `{name}`"))?;
    let value = s
        .space
        .read_cell(s.root_caller, s.fiber, *cell)
        .map_err(|err| err.to_string())?;
    let lo_core::Value::Field { fiber, site } = value else {
        return Err("expected a field".into());
    };
    if fiber != s.fiber {
        return Err("field belongs to a different fiber".into());
    }
    let number = |n: &str| {
        n.parse::<i64>()
            .map_err(|_| format!("invalid integer `{n}`"))
    };
    s.space.fibers[&fiber]
        .fields
        .explain(site, number(x)?, number(p)?, number(y)?)
        .map_err(|err| err.to_string())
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
        [cmd, ..] if cmd.starts_with(':') => Err(HELP.into()),
        _ => Ok(line.into()),
    }
}

fn show_discoveries(report: &lo_lang::SessionRunReport) {
    for d in &report.discoveries {
        println!(
            "{} joined {} {:?} ({} trials, {} unavailable public inputs)",
            d.observer, d.provider, d.inputs, d.trials, d.unavailable
        );
        if !d.counters.is_empty() {
            println!("New signal counters {:?}", d.counters);
        }
    }
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let Some((file, watch)) = args.split_first() else {
        return Err(
            "usage: lifeop live <session.lo, package or snapshot.json> [public cells to watch...]"
                .into(),
        );
    };
    let path = Path::new(file);
    let base = if path.is_dir() {
        Some(path)
    } else {
        path.parent()
    };
    let (mut session, checks) = if path.is_file() && path.extension().is_some_and(|e| e == "json") {
        (SpaceSession::open_image(path)?, 0)
    } else {
        let (session, report) = execute_session_with_space(path)?;
        show_discoveries(&report);
        (session, report.assertions_passed)
    };
    for name in watch {
        if !session.cells.contains_key(name) {
            return Err(format!("unknown public cell `{name}`"));
        }
    }
    println!("{} loaded, {} checks passed", session.space.name, checks);
    println!("{HELP}");
    display(&session, watch);
    let mut watch = watch.to_vec();
    let mut passed = checks;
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
            ":checks" => {
                println!("{passed} checks passed in this session");
                continue;
            }
            _ if line.split_whitespace().next() == Some(":watch") => {
                let names: Vec<_> = line.split_whitespace().skip(1).map(String::from).collect();
                if let Some(name) = names.iter().find(|n| !session.cells.contains_key(*n)) {
                    let err = format!("unknown public cell `{name}`");
                    if !interactive {
                        return Err(err);
                    }
                    eprintln!("{err}");
                } else {
                    watch = names;
                    display(&session, &watch);
                }
                continue;
            }
            _ if line.split_whitespace().next() == Some(":why") => {
                match why(&session, line) {
                    Ok(proof) => println!("{proof}"),
                    Err(err) if interactive => eprintln!("{err}"),
                    Err(err) => return Err(err),
                }
                continue;
            }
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
        let result = if line.split_whitespace().next() == Some(":load") {
            let file = line[":load".len()..].trim();
            session.load_extension(Path::new(file))
        } else {
            statement(line).and_then(|body| session.execute_live_input(&body, base))
        };
        match result {
            Ok(r) => {
                passed += r.assertions_passed;
                show_discoveries(&r);
                if line.starts_with(":load") {
                    println!(
                        "{} loaded, {} checks passed",
                        r.session_name, r.assertions_passed
                    );
                }
            }
            Err(err) if interactive => eprintln!("{err}"),
            Err(err) => return Err(err),
        }
        display(&session, &watch);
    }
    Ok(())
}
