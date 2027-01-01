// SPDX-License-Identifier: Apache-2.0
// What carries each call of `src/api/` to the server, once, and reads what answered it. It tries
// nothing twice, follows no answer elsewhere and keeps nothing: what to do about a refusal, or
// about a call that has no answer, is the caller's to decide.

/**
 * Where the server is, and the token that it knows the caller by, as `up` writes them. A caller that
 * has no token to give leaves it out, as a page in a browser does whose sign-in is a cookie that no
 * script can read.
 */
export interface Credentials {
  /** The server's address, as `http://127.0.0.1:7171`. */
  url: string;
  /** The caller's token, which goes to that address alone. Where it is left out, a call is sent with no `authorization` header. */
  token?: string;
}

/** One call of an endpoint, as its function in `src/api/` makes it. */
export interface Call {
  /** The endpoint's method. */
  method: string;
  /** The endpoint's path, whose parts in braces `parts` fills. */
  path: string;
  /** What fills each part of the path, by its name there. */
  parts: Record<string, string>;
  /** What the call sends in its headers, by the header's name. One named `authorization`, in any case of letters, is not sent: the credentials alone say who calls. */
  headers?: Record<string, string>;
  /** What the query holds, by its name there. One that the caller left out is not sent. */
  query?: Record<string, number | string | undefined>;
  /** What the call sends as its body, written as JSON. */
  body?: unknown;
}

/**
 * Why a call has no answer of the server's: no request can carry it, so nothing was sent; nothing
 * answered; or what answered is no envelope, as a gateway's own page, or is lines that broke off
 * before their end or hold one that is no JSON, and `status` is then its status. The first two have no status, and are told
 * apart by `cause`: absent where nothing was sent, and the failure below where nothing answered. A
 * command that has no answer may have been written all the same: sent again under the same key, it
 * is written once.
 */
export class Unanswered extends Error {
  override readonly name = "Unanswered";
  /** The HTTP status of what answered, where something did. In a browser it is 0 for a redirect, which is not followed and whose own status the browser keeps to itself. */
  readonly status: number | undefined;

  constructor(message: string, status?: number, options?: ErrorOptions) {
    super(message, options);
    this.status = status;
  }
}

/** Returns the request of a call, or fails where none can carry it to its endpoint: a value that no header or no address holds, or a part of the path that is `.` or `..`, by which an address would name another endpoint. */
function requested({ url, token }: Credentials, call: Call): Request {
  const path = call.path.replaceAll(/\{([^{}]+)\}/gu, (_whole, name: string) =>
    encodeURIComponent(call.parts[name] ?? ""),
  );
  const at = new URL(`${url.replace(/\/$/u, "")}${path}`);
  if (!at.pathname.endsWith(path)) {
    throw new Unanswered("The address would name another endpoint.");
  }
  for (const [name, value] of Object.entries(call.query ?? {})) {
    if (value !== undefined) {
      at.searchParams.set(name, String(value));
    }
  }
  const headers = new Headers(call.headers);
  if (token === undefined) {
    headers.delete("authorization");
  } else {
    headers.set("authorization", `Bearer ${token}`);
  }
  if (call.body !== undefined) {
    headers.set("content-type", "application/json");
  }
  // It sets no `credentials`, since a browser's default sends a cookie to the page's own origin and to no other.
  return new Request(at, {
    method: call.method,
    headers,
    body: call.body === undefined ? null : JSON.stringify(call.body),
    cache: "no-store",
    redirect: "manual",
  });
}

/** Returns whether what answered is an envelope: a result or a refusal, each with the command that it answers. */
function isEnvelope(read: unknown): boolean {
  return (
    typeof read === "object" &&
    read !== null &&
    "command" in read &&
    "ok" in read &&
    ((read.ok === true && "result" in read) || (read.ok === false && "error" in read))
  );
}

/** Carries a call to the server once, and returns what answered it, unread. It fails with `Unanswered` where nothing was sent or nothing answered. */
async function carried(credentials: Credentials, call: Call): Promise<Response> {
  let request: Request;
  try {
    request = requested(credentials, call);
  } catch {
    // The error is not passed on as the cause: its words can hold the token.
    throw new Unanswered(
      "The call holds what no request of HTTP can carry to its endpoint, so nothing was sent.",
    );
  }
  try {
    return await fetch(request);
  } catch (error) {
    throw new Unanswered("Nothing answered the call.", undefined, { cause: error });
  }
}

/** Reads what answered a call as an envelope, or fails with `Unanswered` where it is none. */
async function enveloped<Answer>(response: Response): Promise<Answer> {
  const { status } = response;
  let read: unknown;
  try {
    read = await response.json();
  } catch (error) {
    throw new Unanswered("What answered the call is no envelope.", status, { cause: error });
  }
  if (!isEnvelope(read)) {
    throw new Unanswered("What answered the call is no envelope.", status);
  }
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what an envelope of the server's holds is the contract's to say, which its own tests hold it to, and is not judged again here
  return read as Answer;
}

/**
 * Carries a call to the server once, and returns the envelope that answered it, a result or a
 * refusal, whatever its HTTP status. It fails with `Unanswered` where no envelope answered.
 */
export async function send<Answer>(credentials: Credentials, call: Call): Promise<Answer> {
  return enveloped<Answer>(await carried(credentials, call));
}

/** Reads one line of an answer, or fails with `Unanswered` where it is no JSON, as an empty one is not. */
function lineOf(text: string, status: number): unknown {
  try {
    const line: unknown = JSON.parse(text);
    return line;
  } catch (error) {
    throw new Unanswered("A line of what answered the call is no JSON.", status, { cause: error });
  }
}

/**
 * Reads the lines of an answer as they arrive, up to the one that holds `end`, and then the answer
 * to its close: whatever comes of it after that line is dropped, and a break there is no failure,
 * since the lines are whole. It fails with `Unanswered` where the answer breaks off before that
 * line, and at a line that is no JSON.
 *
 * @yields {Line} each line, once it arrived whole.
 */
async function* arriving<Line>(
  body: ReadableStream<Uint8Array>,
  status: number,
): AsyncGenerator<Line, void> {
  const broken = "The lines that answered the call broke off before their end.";
  const decoder = new TextDecoder();
  let rest = "";
  let hasEnded = false;
  try {
    for await (const bytes of body) {
      // An answer that is left before its close is a failed request to a browser, which over HTTP/1.1
      // drops the connection with it.
      if (hasEnded) {
        continue;
      }
      const texts = `${rest}${decoder.decode(bytes, { stream: true })}`.split("\n");
      rest = texts.pop() ?? "";
      for (const text of texts) {
        const line = lineOf(text, status);
        // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what a line of the server's holds is the contract's to say, as an envelope's is
        yield line as Line;
        if (typeof line === "object" && line !== null && "end" in line) {
          hasEnded = true;
          break;
        }
      }
    }
  } catch (error) {
    if (error instanceof Unanswered) {
      throw error;
    }
    if (!hasEnded) {
      throw new Unanswered(broken, status, { cause: error });
    }
  }
  if (!hasEnded) {
    throw new Unanswered(broken, status);
  }
}

/**
 * Carries a call to the server once, and returns the lines that answered it, given one by one as
 * they arrive, the last of them the one that holds `end`; or the envelope of a refusal, whatever its
 * HTTP status. It fails with `Unanswered` where neither answered, and so does the reading of lines
 * that break off before their end or hold one that is no JSON: what was read of them stands, and a
 * reader goes on after the last of them. The answer's media type is read without its parameters. After a page that ended, a reader goes on from the `after` of its end, whatever the page
 * held.
 *
 * The line that holds `end` is given at once. A reader that asks for more is given nothing, once the
 * answer closed: by then a browser counts the request as one that succeeded, and keeps its connection
 * for the next. How long to wait for that is the reader's to say, as it is for a line; one that stops
 * before the close, at the end or sooner, cancels the answer.
 */
export async function lines<Line, Refused>(
  credentials: Credentials,
  call: Call,
): Promise<AsyncGenerator<Line, void> | Refused> {
  const response = await carried(credentials, call);
  const media = response.headers.get("content-type")?.split(";")[0]?.trim();
  if (media === "application/x-ndjson" && response.body !== null) {
    return arriving<Line>(response.body, response.status);
  }
  return enveloped<Refused>(response);
}
