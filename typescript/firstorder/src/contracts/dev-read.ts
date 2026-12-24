// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/dev-read.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a command answers.
 */
export type Envelope = Answered | Refused;

/**
 * The answer of a command that did what was asked.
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
  /**
   * What it answers.
   */
  result: ForgeAnswers;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What the forge answered of one pull asked: the pull as found, or the pull and why it was not found. A closed set: a pull asked is found or it is not.
 */
export type ForgeAnswer =
  | {
      found: PullFound;
    }
  | {
      not_found: {
        /**
         * The pull, as it was asked.
         */
        pull: PullRef;
        /**
         * Why the forge did not find it.
         */
        failure: ForgeFailure;
      };
    };

/**
 * What `dev read` answers: for each pull asked, in the order asked, the pull as found or the failure (of the forge) that says why it was not found.
 */
export type ForgeAnswers = ForgeAnswer[];

/**
 * What the forge holds of one pull at one moment, before any rule judges it: its state (of a pull), and what says whose it is, where it stands and which cards it is for.
 */
export type PullFound = {
  /**
   * The pull, by the repository and the number that it was asked by.
   */
  pull: PullRef;
  /**
   * Whether it is a draft, which its author has not yet offered to merge.
   */
  draft: boolean;
  /**
   * Its latest commit, as the forge holds it for the pull, whether or not its branch still stands.
   */
  latest: Commit;
  /**
   * The branch that it was opened from.
   */
  branch: BranchName;
  /**
   * Whether its branch stands in another repository, a fork, rather than in its own.
   */
  fork: boolean;
  /**
   * The account that opened it.
   */
  author: Account;
  /**
   * Its text (of a pull), as its author and its editors left it; empty where it has none.
   */
  text: string;
} & (
  | {
      state: "open";
    }
  | {
      state: "merged";
      /**
       * The commit that its merge made on its base.
       */
      commit: Commit;
    }
  | {
      state: "closed";
    }
);

/**
 * A pull, by its repository and its number there.
 */
export interface PullRef {
  /**
   * Its repository.
   */
  repository: RepositoryName;
  /**
   * Its number in that repository.
   */
  number: PullNumber;
}

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * A pull's number in its repository, from 1.
 */
export type PullNumber = number;

/**
 * A commit, by its id: forty lowercase hexadecimal digits.
 */
export type Commit = string;

/**
 * A branch of a repository, by its name.
 */
export type BranchName = string;

/**
 * An account of the forge: a person's, or a bot's, which is a program's account.
 */
export type Account =
  | {
      person: Login;
    }
  | {
      bot: Login;
    };

/**
 * An account of the forge, by its login.
 */
export type Login = string;

/**
 * Why the forge did not find one pull, from a set that may grow, written under `why`: each case says whether asking again may answer.
 */
export interface ForgeFailure {
  /**
   * Which case this is, from a set that may grow. The definition named `ForgeFailure.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `missing`: The forge knows no such pull, or knows the program and does not show it the pull, which it may answer alike. Asking again answers the same until the pull or the program's rights change. `refused`: The forge refused the program's credentials, so that it does not know who asks. Asking again answers the same until they are mended. `limited`: The forge takes no more of the program's questions until `until`. Asking again before then answers the same, and after it may answer. `unreachable`: The forge did not answer in time, failed as it answered, or limited the program's questions without saying until when. Asking again later may answer. `unreadable`: The forge answered in a form that the program cannot read. Asking again answers the same until the forge or the program changes.
   */
  why: string;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
  value?: Scalar;
  /**
   * What leaving it out means.
   */
  default?: Scalar;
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
 * A value that is written as one word of a command line.
 */
export type Scalar = number | string;

/**
 * The answer of a command that did not do what was asked.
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

export interface ForgeFailureMissing {}

export interface ForgeFailureRefused {}

export interface ForgeFailureLimited {
  /**
   * When the forge takes the program's questions again.
   */
  until: Time;
}

export interface ForgeFailureUnreachable {}

export interface ForgeFailureUnreadable {}
