use ara1775::grafico::grafico_svg;
use ara1775::nucleo::{demo_json, report_json, report_text};
use ara1775::web::serve;
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1775 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print!("{}", report_text(&demo_json())); ExitCode::SUCCESS }
        Some("plan") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1775 plan <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print!("{}", report_text(&text)); let _ = report_json(&text); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) { Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS } Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1775 <demo|plan <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
