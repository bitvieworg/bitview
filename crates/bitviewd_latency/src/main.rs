use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    process::{self, ExitCode},
    result::Result as StdResult,
};

mod analysis;
mod group;
mod input;
mod record;
mod report;
mod routes;

type Result<T> = StdResult<T, Box<dyn Error>>;

fn run() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let (Some(dir), None) = (args.next().map(PathBuf::from), args.next()) else {
        return Err("usage: bitviewd_latency <bitviewdir>".into());
    };
    let files = input::discover(&dir.join("logs"))?;
    let analysis = analysis::Analysis::read(&files)?;
    let report = report::render(&analysis)?;
    let path = dir.join("latency.md");
    // Replace the report without following an existing symlink or truncating a
    // hard-linked source file. A failed write leaves the previous report intact.
    let mut attempt = 0u32;
    let (tmp, mut output) = loop {
        let candidate = dir.join(format!(".latency.md.tmp.{}-{attempt}", process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => attempt += 1,
            Err(err) => return Err(err.into()),
        }
    };
    let write_res = output.write_all(report.as_bytes());
    drop(output);
    if let Err(err) = write_res.and_then(|()| fs::rename(&tmp, &path)) {
        let _ = fs::remove_file(&tmp);
        return Err(err.into());
    }
    println!("Report written to {}", path.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bitviewd_latency: {e}");
            ExitCode::FAILURE
        }
    }
}
