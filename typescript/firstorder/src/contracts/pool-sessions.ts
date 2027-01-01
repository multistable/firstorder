// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pool-sessions.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What the sessions of a pool run as in its cluster, as the chart that made their namespace was given it.
 */
export interface PoolSessions {
  /**
   * The program's own image, by its digest, which a session runs whose kind is given none.
   */
  image: string;
  /**
   * What each kind of session is given.
   */
  kinds: SessionKinds;
  /**
   * The runtime class of each pod. Absent where each has the cluster's own.
   */
  runtime_class?: string;
  /**
   * The labels that the node of each pod carries: none where any node will do.
   */
  node_selector: {
    [k: string]: string;
  };
  /**
   * The taints of a node that each pod tolerates, in the order in which the rule of admission asks for them.
   */
  tolerations: SessionToleration[];
  /**
   * The annotations of each Job and of its pod, each with its value.
   */
  annotations: {
    [k: string]: string;
  };
}

/**
 * What each kind of session is given, every kind stated.
 */
export interface SessionKinds {
  /**
   * What a session that writes is given.
   */
  build: SessionKind;
  /**
   * What a session that only reads is given.
   */
  investigate: SessionKind;
}

/**
 * What the sessions of one kind are given.
 */
export interface SessionKind {
  /**
   * The service account, by which the rule of admission tells the kind.
   */
  account: string;
  /**
   * The kind's own image, by its digest, which runs the command that it was built with. It says itself as which user it runs, and a node begins none that says root, or that names no number. Absent where the kind runs the program's own image, as a scripted turn.
   */
  image?: string;
  /**
   * The share of the processor, as Kubernetes writes one: a session's request and its limit.
   */
  cpu: string;
  /**
   * The memory, likewise.
   */
  memory: string;
  /**
   * The room of the folder that the session may write, likewise.
   */
  scratch: string;
  /**
   * The names of the Secrets whose files the session reads, each of which exists in the sessions' namespace.
   */
  secrets: string[];
  /**
   * Whether the session may write the root of its container. Absent where it may not.
   */
  writable_root?: boolean;
}

/**
 * A taint of a node that a session's pod tolerates, in Kubernetes' own words, each absent where the chart was given none.
 */
export interface SessionToleration {
  /**
   * The taint's key.
   */
  key: string;
  /**
   * How its value is compared: `Equal` or `Exists`.
   */
  operator?: string;
  /**
   * Its value.
   */
  value?: string;
  /**
   * Its effect, or every effect where there is none.
   */
  effect?: string;
}
