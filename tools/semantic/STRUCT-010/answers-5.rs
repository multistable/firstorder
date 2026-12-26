/// Answers the `words` that follow the program's name with the parts of `program`: writes to `output` each line that the command says, each on its own line, and then the answer's line, and returns the status to exit with.
///
/// `dev cases` reads its cases from `input`. A caller that closed the output has read all that it wants, so that is no error.
///
/// [`takes`] reads a line as this does, with no part of the program, and shows it; the command line's tests make their `Program` once, of the stand-ins that the crate hands up under its feature `testing`.
///
/// # Errors
///
/// Where `output` cannot be written to for any other reason.
pub fn run(
    program: &Program<'_>,
    words: &[OsString],
    mut input: impl BufRead,
    output: &mut impl Write,
) -> std::io::Result<u8> {
    let mut unwritten = None;
    let answer = answered(
        COMMANDS,
        program,
        words,
        &mut input,
        &mut sayer(output, &mut unwritten),
    )?;
    if let Some(error) = unwritten {
        return Err(error);
    }
    written(&answer.line, answer.exit, output)
}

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

/// Returns what writes each line that a command says before its answer to `output`, and answers whether it went out: a reader that went away is no fault, and the line counts as gone out. It keeps the first failure of any other kind in `unwritten`, which the command ends with.
fn sayer<'a, W: Write>(
    output: &'a mut W,
    unwritten: &'a mut Option<std::io::Error>,
) -> impl FnMut(&Saying) -> bool + 'a {
    move |saying| match said(saying, output) {
        Ok(()) => true,
        Err(error) => {
            unwritten.get_or_insert(error);
            false
        }
    }
}

/// Writes the line `saying`, which a command says before its answer, and its newline to `output`, as [`written`] writes the answer: a reader that went away is no fault.
fn said(saying: &Saying, output: &mut impl Write) -> std::io::Result<()> {
    written(&serde_json::to_string(saying)?, 0, output).map(|_| ())
}
