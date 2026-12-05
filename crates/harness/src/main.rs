//! `harness <file.wav> [--block <samples>]`
//!
//! Runs the engine over a WAV file and prints the notes it detected, then how
//! fast the engine worked.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "\
Runs the engine over a WAV file and prints the notes it detected.

Usage: harness <file.wav> [--block <samples>]

  --block <samples>   Feed the engine blocks of this many samples, as a sound
                      card would. The result does not depend on it. Default 128.";

struct Arguments {
    file: PathBuf,
    block: usize,
}

fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Arguments, String> {
    let mut file = None;
    let mut block = 128;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--block" => {
                let value = arguments.next().ok_or("--block needs a number")?;
                block = value
                    .parse()
                    .map_err(|_| format!("--block needs a whole number, not \"{value}\""))?;
            }
            option if option.starts_with("--") => return Err(format!("unknown option {option}")),
            _ if file.is_none() => file = Some(PathBuf::from(argument)),
            _ => return Err("only one file can be given".to_string()),
        }
    }
    Ok(Arguments {
        file: file.ok_or("no file given")?,
        block,
    })
}

fn main() -> ExitCode {
    let arguments = match parse(std::env::args().skip(1)) {
        Ok(arguments) => arguments,
        Err(problem) => {
            eprintln!("{problem}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let started = Instant::now();
    let result = harness::read_wav(&arguments.file).and_then(|audio| {
        let reading_took = started.elapsed();
        let run = harness::run(&audio, arguments.block)?;
        Ok((audio, run, started.elapsed() - reading_took))
    });
    let (audio, run, engine_took) = match result {
        Ok(done) => done,
        Err(problem) => {
            eprintln!("{}: {problem}", arguments.file.display());
            return ExitCode::FAILURE;
        }
    };

    for &event in &run.events {
        println!("{}", harness::describe(event, run.sample_rate));
    }
    let notes = run
        .events
        .iter()
        .filter(|event| matches!(event, engine::Event::NoteOn { .. }))
        .count();
    let share = 100.0 * engine_took.as_secs_f64() / audio.seconds().max(f64::MIN_POSITIVE);
    println!(
        "{notes} notes in {:.2} s of audio at {} Hz. The engine took {:.3} s, {share:.1}% of real time.",
        audio.seconds(),
        audio.sample_rate,
        engine_took.as_secs_f64(),
    );
    ExitCode::SUCCESS
}
