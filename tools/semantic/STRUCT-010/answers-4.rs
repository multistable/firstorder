/// Writes `line` and its newline to `output`, and returns `exit`.
fn written(line: &str, exit: u8, output: &mut impl Write) -> std::io::Result<u8> {
    let line = format!("{line}\n");
    let written = output
        .write_all(line.as_bytes())
        .and_then(|()| output.flush());
    match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
        Ok(()) | Err(_) => Ok(exit),
    }
}

/// Writes the line `saying`, which a command says before its answer, and its newline to `output`, as [`written`] writes the answer: a reader that went away is no fault.
fn said(saying: &Saying, output: &mut impl Write) -> std::io::Result<()> {
    written(&serde_json::to_string(saying)?, 0, output).map(|_| ())
}
