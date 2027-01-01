// SPDX-License-Identifier: Apache-2.0
//! Whose an installation is, as a port: the forge is asked it with the code that a person's browser brought back.

use std::fmt::{self, Debug, Formatter};

use landing_domain::{Covers, InstallationAccount, InstallationId};

use crate::Failed;

/// The code (of the forge): what the forge gives a person's browser that it sends back to the program, which is exchanged there once for the person's token.
///
/// It is a secret: it has no `Display`, its `Debug` writes nothing of it, and [`ForgeCode::reveal`] alone gives its text.
#[derive(Clone, PartialEq, Eq)]
pub struct ForgeCode(String);

impl ForgeCode {
    /// Returns the code that `text` is, as it came back, or none where `text` is empty. Whether it is worth anything is the forge's to say.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// Returns the code's text: the one way out of a secret, so that a reader finds each place that hands it on.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl Debug for ForgeCode {
    /// Writes the type, and nothing of the code.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("ForgeCode(…)")
    }
}

/// What the forge says of an installation whose account the person owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owned {
    /// The account.
    pub account: InstallationAccount,
    /// Which of its repositories the installation covers.
    pub covers: Covers,
}

/// The exchange (of a code) at the forge. One call is the whole of it: whatever the forge is asked, each question once, and the person's token, which the program holds no longer than the call and which is in no answer of it. Nobody takes that token back at the forge, where it opens what it opened until the forge ends it.
pub trait Exchange: Send + Sync {
    /// Exchanges `code`, and returns what the forge says of `installation`, whose account the person owns who brought the code back.
    ///
    /// # Errors
    ///
    /// The case of [`Unowned`] that holds.
    fn exchange(
        &self,
        code: &ForgeCode,
        installation: InstallationId,
    ) -> impl Future<Output = Result<Owned, Unowned>> + Send;
}

/// Why the forge does not say that the person owns the installation's account, each case for what whoever asked does next. It holds nothing that the forge wrote.
///
/// Where it is not [`Unowned::Misconfigured`] or [`Unowned::Failed`], it is the answer, and the code is to be dropped: the same code meets the same, or is worth nothing any more. Of those two the forge did not take the code, as far as the program can tell, so the same may be asked again for as long as the code lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unowned {
    /// The forge says that the account is not the person's, nor an organisation's that they own; or the account is of a sort that the program does not know, of which it cannot tell. An owner of the account has to bring a code of their own.
    NotTheirs,
    /// The installation is not among those that the forge lists for the person, as far as the list is read: it is somebody else's, or the app was taken away again. Of its account nothing is known, and the person is told no more than where it is [`Unowned::NotTheirs`].
    NotListed,
    /// The forge gives nothing for the code: it is wrong, it was used before, or it is too old. The person has to begin again.
    Lost,
    /// The forge does not let the app read for this person who the organisation's members are, so that nobody can say whether they own it. An owner of the organisation has to let it; or, where the organisation signs its people in by itself, the person does that at the forge first. Then the person begins again.
    MembersUnread,
    /// The forge gives nothing for the code until the person has shown it that their email address is theirs: they do that at the forge, and begin again.
    Unverified,
    /// The forge does not take what whoever runs the program set for the app, its client id, its client secret or the address that it sends a browser back to: they have to mend it. The code is not spent: the same may be asked again, and answers once they have, where the code lasts that long.
    Misconfigured,
    /// The forge itself failed before it took the code, as the case says: it was sent nothing, as where no connection to it was made, or it answered that it could not serve the question. The code is not spent, and the same may be asked again.
    Failed(Failed),
    /// The forge itself failed, as the case says, once it had taken the code, or may have: the connection broke, or its time ran out, before it had answered whole what the code was sent with, or it gave the person's token and failed a question after that, refused where it did not take the token that it had just given. The code is spent, so the same is not asked again: the person has to begin again.
    Spent(Failed),
}
