// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/card-view.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a command answers.
 */
export type Envelope = Answered | Refused;
/**
 * A card's id.
 */
export type CardId = string;
/**
 * What a check holds up until it passes, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `brief`: Handing in the brief. `build`: The first build. `landing`: The move into landing. `merge`: Every merge. `done`: Closing the card.
 */
export type Stage = string;
/**
 * What kind of failure it was. A caller branches on it, and never on the message. A reader that meets a code that it does not know acts on the refusal's class. Known values: `no_card`: No card has this id, key or alias. `no_comment`: The card has no comment with this id. `no_ask`: The card has no ask with this id. `no_link`: The card has no link with this id. `no_check`: The card has no check of this name. `no_tag`: The card carries no tag of this name. `tag_conflict`: The tag cannot stand beside a tag that the card already has. `held`: A hold on the card stops what was asked. `already_settled`: The ask is settled already: answered, withdrawn or defaulted. `duplicate`: What the command would add is on the card already. `over_cap`: A limit of the policy is reached. `not_live`: The agent that asked no longer works on the card. `taken`: A person took the card over, and no agent acts on it. `no_brief`: The move needs a brief, and the card has none. `person_signoff`: The card's work waits for a sign-off, which only a person gives. `reopen_window`: The card closed too long ago to be taken back into work. `person_column`: A person moves a card into that role, never an agent. `person_acceptance`: A move to waiting to start accepts the card, which only a person does. `platform_column`: The platform moves a card into that role, never an agent. `before_acceptance`: The card has not passed the gate: it stands in a role that waits for a yes. `no_such_move`: Nothing opens what was asked of the card as it stands. `stale`: The card is not at the revision that the command expected: a line was written on it since the caller read it. Read the card again, and send what is still wanted under a new key. `key_reused`: The key was given before with another command, and a key names one command: send this one under a new key. `newer_card`: The card holds a line that a newer program wrote, of a kind or a shape that this program does not know, so this program neither shows the card nor decides anything on it. `address_taken`: The address to listen on is held by another program. `not_signed_in`: The request shows no token of ours that the program keeps: none, one that does not read as a token, or one that it does not know. `token_ended`: The token that the request shows has ended. `not_yours`: The card, or what was asked of it, is another's. `person_only`: Only a person may ask this, never an agent. `never_waivable`: No one may waive this check: continuous integration, a sign-off or an approval. `not_an_engineer`: The cited words are not an engineer's, and only an engineer's accept a card. `not_the_reporter`: The cited words are not the reporter's, and only the reporter's drop a card. `not_citable`: The move takes no citation. `not_on_card`: The cited words are not on the card. `not_a_person`: The cited words are no person's. `before_brief`: The cited words came before the brief that they would answer. `empty_words`: The words are empty. `too_long`: The words are longer than the program takes. `bad_ref`: A reference is malformed, or names something of the wrong sort. `bad_request`: The request is one that the program cannot take as it is written, where a command line would have been refused before any request left: a `check` that says `waived`, a `split` with no piece, or, in the order that an endpoint reads a request, a path or a method that no endpoint holds, a command that the program does not know, a body past its endpoint's limit, or a body that is not the command's. The message says which, and what to send instead. `bad_key`: The command is given no key, or one that is not a key: 1 to 255 characters of visible ASCII. `not_a_case`: A line of input is no recorded case: it is no JSON, names no rule, or holds a value that its rule cannot read, or one by reference. `unknown_rule`: A case names a rule that this program does not know. `bad_policy`: The policy does not hold: a file of it is missing, is none of its files or cannot be read as a file of text, or a file holds what its shape or the context that judges it refuses; `details` lists its problems. `drifted`: A card as kept differs from the fold of its lines, so what the store keeps of it is not what its log says; `details` names each such card by its id, beside the replay's counts. `busy`: The store could not answer this time: a lock or a connection was not given in time, or the connection went. The same command, run again, may succeed; one sent under a key is kept once at most. `away`: Something that the program needs in order to answer, the database or the server that it calls, cannot be reached now or did not answer in time; a refusal names it by its host, with its port or its database's name, and never by a user or a password. `bug`: The program failed, and its trace says where. `usage`: The command line names no command, or gives one what it does not take: a word, a value that does not read, or an address that cannot be listened on or that its database's server refuses.
 */
export type Code = string;

/**
 * The command did what was asked.
 */
export interface Answered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  result: CardView;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}
/**
 * What it answers.
 */
export interface CardView {
  /**
   * Its id.
   */
  id: string;
  /**
   * Its key: its board's prefix, `-`, and its number.
   */
  key: string;
  /**
   * Its board.
   */
  board: string;
  /**
   * Its number on the board.
   */
  number: number;
  /**
   * Its title.
   */
  title: string;
  /**
   * Its body.
   */
  body: string;
  /**
   * Its type. Absent until someone gives it one.
   */
  type?: string;
  /**
   * How urgent it is.
   */
  priority: number;
  /**
   * Who asked for it.
   */
  reporter: string;
  /**
   * The actor that created it.
   */
  creator: string;
  /**
   * Who answers for its work. Absent until someone is given it.
   */
  engineer?: string;
  holder: Holder;
  /**
   * The role of its column.
   */
  role: string;
  /**
   * The card that it grew out of. Absent where it grew out of none.
   */
  from?: string;
  /**
   * How many lines of the log are about it.
   */
  revision: number;
  /**
   * Whether its work waits for a person's yes, as its board judges it. Absent where the policy states no board of the card's.
   */
  gate?: string;
  closed?: ClosedView;
  /**
   * The pieces that it was split into, in their order.
   */
  pieces: CardId[];
  /**
   * Its tags, in the order of their names.
   */
  tags: TagAdded[];
  /**
   * Its links, in the order of their ids.
   */
  links: LinkAdded[];
  /**
   * Its comments, in the order of their ids.
   */
  comments: CommentView[];
  /**
   * Its files, in the order of their ids.
   */
  files: FileAttached[];
  /**
   * Its asks, in the order of their ids.
   */
  asks: AskView[];
  /**
   * Its checks, each with its setter.
   */
  checks: CheckView[];
  brief?: BriefView;
  /**
   * The state of the check `signoff` on the card's change. Absent until one is said.
   */
  change_signoff?: string;
}
/**
 * Who may act on it.
 */
export interface Holder {
  /**
   * Which case this is, from a set that may grow. The definition named `Holder.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `program`: The program: its agents may work on the card. `person`: A person, and no agent acts on the card. `no_one`: No one, and nothing works on the card.
   */
  who: string;
}
/**
 * When it last entered done or dropped, and how. Absent while it is open.
 */
export interface ClosedView {
  /**
   * When it entered done or dropped.
   */
  at: string;
  /**
   * How it was closed. Absent where a move closed it.
   */
  how?: string;
}
/**
 * The payload of `tag.added`.
 */
export interface TagAdded {
  /**
   * The tag.
   */
  name: string;
  /**
   * Whether the policy declared no tag of that name when it was added, so that it had no effect then, and keeps none.
   */
  plain: boolean;
}
/**
 * The payload of `link.added`.
 */
export interface LinkAdded {
  /**
   * The link's id.
   */
  link: string;
  /**
   * What sort of thing it ties the card to.
   */
  kind: string;
  target: Target;
}
/**
 * What it points at.
 */
export interface Target {
  /**
   * Which case this is, from a set that may grow. The definition named `Target.` and the case is what `locator` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: Another card, by its id. `address`: A thing outside the board, by its address.
   */
  form: string;
  /**
   * The case's own value, as the definition named for the sum and its `form` says.
   */
  locator: {
    [k: string]: unknown;
  };
}
/**
 * A comment on a card, as last written: with its words, unless they are private and the reader neither wrote them nor is whom they are for.
 */
export interface CommentView {
  /**
   * Its id.
   */
  comment: string;
  /**
   * Who wrote it.
   */
  author: string;
  /**
   * The door that they came through.
   */
  via: string;
  /**
   * When it was first written.
   */
  at: string;
  /**
   * The comment that it answers. Absent where it answers none.
   */
  reply_to?: string;
  /**
   * Whom it is for.
   */
  to: string;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  /**
   * Its words, as last written. Absent where they are private, and the reader neither wrote them nor is whom they are for.
   */
  body?: string;
  /**
   * How many times it was written, from 1.
   */
  revision: number;
  /**
   * Whether it stands or was withdrawn.
   */
  standing: string;
}
/**
 * The payload of `file.attached`.
 */
export interface FileAttached {
  /**
   * The file's id.
   */
  file: string;
  /**
   * Its name.
   */
  name: string;
  /**
   * Its media type, as `text/plain`.
   */
  media_type: string;
  /**
   * Its size, in bytes.
   */
  bytes: number;
  /**
   * The SHA-256 of its content, in hexadecimal.
   */
  sha256: string;
}
/**
 * An ask on a card: whom it is for, as it was put, and where it stands; as it was put, unless it is private and the reader neither asked it nor is whom it is for.
 */
export interface AskView {
  /**
   * Its id.
   */
  ask: string;
  /**
   * Whom it is for.
   */
  to: string;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  put?: AskPut;
  /**
   * Who asked.
   */
  asker: string;
  /**
   * When it reached its addressee. Absent until then.
   */
  shown?: string;
  /**
   * How it was settled. Absent while it is open.
   */
  settled?: string;
  /**
   * The option that answered it. Absent where words alone answered it, it is not answered, or the ask as it was put is absent.
   */
  option?: string;
}
/**
 * The ask, as it was put. Absent where it is private, and the reader neither asked it nor is whom it is for.
 */
export interface AskPut {
  /**
   * The ask's id.
   */
  ask: string;
  /**
   * What sort of question it is.
   */
  kind: string;
  /**
   * Whom it is for.
   */
  to: string;
  /**
   * Whether it is for that person alone.
   */
  private: boolean;
  /**
   * The question, in words.
   */
  question: string;
  /**
   * The answers that it offers. Empty where words answer it.
   */
  options: AskOption[];
  /**
   * The option that the asker recommends. Absent where it recommends none.
   */
  recommend?: string;
  default?: AskDefault;
  /**
   * Whether what its answer decides can be undone.
   */
  reversible: boolean;
  /**
   * Whether the card waits on it.
   */
  blocking: boolean;
  /**
   * What the agent needs, which made it ask.
   */
  need: string;
}
/**
 * One answer that an ask offers.
 */
export interface AskOption {
  /**
   * The option's key, which an answer names.
   */
  key: string;
  /**
   * What the option says.
   */
  text: string;
}
/**
 * The option that it takes when no one answers in time. Absent where it waits for an answer.
 */
export interface AskDefault {
  /**
   * The option taken.
   */
  option: string;
  /**
   * How long after the ask was shown it is taken, in whole seconds: the unit is in the name, so that no caller sends minutes.
   */
  after_seconds: number;
}
/**
 * A check on a card: its latest state, and its setter.
 */
export interface CheckView {
  /**
   * The actor that first set it on the card, who alone sets its state after.
   */
  setter: string;
  set: CheckSet;
}
/**
 * Its latest state, with its stages, as the last line that set it or waived it left it.
 */
export interface CheckSet {
  /**
   * The check's name.
   */
  check: string;
  /**
   * What it is said of.
   */
  subject: string;
  /**
   * What it holds up until it passes.
   */
  stages: Stage[];
  /**
   * Where it stands.
   */
  state: string;
  /**
   * Where to read more of it. Absent where there is no such place.
   */
  url?: string;
  /**
   * What its owner says of its state. Absent where they say nothing.
   */
  detail?: string;
}
/**
 * Its latest brief. Absent until one is handed in.
 */
export interface BriefView {
  /**
   * The comment that holds it.
   */
  comment: string;
  /**
   * Its revision.
   */
  revision: number;
  /**
   * When it was handed in.
   */
  at: string;
}
/**
 * A command that can be run next.
 */
export interface NextAction {
  /**
   * The command line. It runs as written or, with `params`, once each placeholder is filled.
   */
  command: string;
  /**
   * What running it does, in one sentence.
   */
  description: string;
  /**
   * What each placeholder of the command takes, by its name.
   */
  params?: {
    [k: string]: Param;
  };
}
/**
 * What one placeholder of a command takes.
 */
export interface Param {
  /**
   * The value to give, known from this answer.
   */
  value?: number | string;
  /**
   * What leaving it out means.
   */
  default?: number | string;
  /**
   * The only values that it takes.
   */
  enum?: string[];
  /**
   * What it means in the command.
   */
  description?: string;
}
/**
 * The command did not.
 */
export interface Refused {
  /**
   * Always false: the command did not do what was asked.
   */
  ok: false;
  /**
   * The command that was asked for, as far as it was understood.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it never ran.
   */
  args?: {
    [k: string]: unknown;
  };
  error: Refusal;
  /**
   * What to do about it. It never says the message again.
   */
  fix?: string;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}
/**
 * One failure. Its class and whether to retry follow from its code, and are never said apart from it.
 */
export interface Refusal {
  code: Code;
  /**
   * The class of the code. Absent from the refusal of an older program.
   */
  class?: string;
  /**
   * What went wrong, in a sentence.
   */
  message: string;
  /**
   * Whether the same command, run again unchanged, may succeed.
   */
  retryable: boolean;
  /**
   * The finer cause, where `code` groups several.
   */
  reason?: string;
  /**
   * The facts of the failure, so that a caller need not read them out of the message.
   */
  details?: {
    [k: string]: unknown;
  };
}
