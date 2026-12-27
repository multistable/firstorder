impl Answer {
    /// Returns the answer that `envelope` writes.
    ///
    /// # Errors
    ///
    /// Where the envelope cannot be written as JSON.
    pub(crate) fn of<R: Serialize>(envelope: &Envelope<R>) -> std::io::Result<Self> {
        Ok(Self {
            line: serde_json::to_string(envelope)?,
            exit: envelope.exit(),
        })
    }
}
