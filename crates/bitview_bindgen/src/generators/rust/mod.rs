mod api;
mod client;
mod tree;
mod types;

use std::{
    fmt::Write as _,
    io::{self, Write as _},
    path::Path,
    process::{Command, Stdio},
    thread,
};

use super::write_if_changed;
use crate::{Endpoint, IndexSetPattern, ValueTypes, model::Model};

pub(crate) fn generate_rust_client(
    model: &Model,
    shape_names: &[String],
    accessors: &[IndexSetPattern],
    value_types: &ValueTypes,
    endpoints: &[Endpoint],
    output_path: &Path,
) -> io::Result<()> {
    let mut output = String::new();

    writeln!(output, "// Auto-generated Bitview Rust client").unwrap();
    writeln!(output, "// Do not edit manually\n").unwrap();
    writeln!(output, "#![allow(non_snake_case)]").unwrap();
    writeln!(output, "#![allow(clippy::useless_format)]").unwrap();
    writeln!(output, "#![allow(clippy::vec_init_then_push)]\n").unwrap();

    client::generate_imports(&mut output);
    client::generate_index_accessors(&mut output, accessors);
    tree::generate_tree(&mut output, model, shape_names, accessors, value_types);
    api::generate_main_client(&mut output, endpoints);

    let output = format_rust(output)?;
    write_if_changed(output_path, &output)
}

fn format_rust(source: String) -> io::Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("failed to open rustfmt stdin"))?;

    let (write_res, output) = thread::scope(|scope| {
        let writer = scope.spawn(move || {
            let res = stdin.write_all(source.as_bytes());
            drop(stdin);
            res
        });
        let output = child.wait_with_output();
        let write_res = writer
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("rustfmt stdin thread panicked")));
        (write_res, output)
    });

    let output = output?;
    if !output.status.success() {
        return Err(io::Error::other(
            "rustfmt failed to format generated client",
        ));
    }
    write_res?;

    String::from_utf8(output.stdout).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}
