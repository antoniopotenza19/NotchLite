# Codex chat dashboard

The bridge in `src/codex_bridge/` connects the panel to the **local Codex daemon already running**. The separate button **Avvia server locale** (Start local server) calls the official manager only on click; **Nuova chat** (New chat) creates a session without sending messages. The program does not read databases, private rollouts, cookies or authentication files. ChatGPT chats are not part of this integration.

## Connection and availability

The official CLI `codex.exe` is required, together with a daemon that exposes the official control socket. The official packages managed in `CODEX_HOME/packages/app-server-daemon/current/bin` and `packages/standalone/current/bin` are looked up first, then the PATH or the App Execution Alias in `%LOCALAPPDATA%\Microsoft\WindowsApps`. The CLI examined is `0.171.0-alpha.13.2`, included in the Codex Windows app `26.1120.6357.0`. The integration can also pass an explicit absolute path to `Bridge::start_with_cli`; it does not run PowerShell to look for it. The optional setting `codex_cli` allows the same explicit path. `check_local` only checks path metadata and the presence of the CLI, with no connections, processes or reading of chats. It is used by the headless check.

Discovery uses `CODEX_HOME`, or `%USERPROFILE%\.codex`, and the official path `app-server-control/app-server-control.sock`. The optional value `codex_socket` can give another absolute local path. The parent is canonicalised; UNC paths and addresses beyond the Windows AF_UNIX limit of 107 bytes are refused. Only the path's metadata is read.

The bridge starts only this subprocess, without a window:

```text
codex.exe app-server proxy --sock <socket-path>
```

`proxy` forwards bytes to the control socket: the client performs the WebSocket handshake and sends JSON-RPC in the tunnel's frames. This differs from the JSONL of a new `codex app-server --listen stdio://`. No TCP/LAN listener is opened. The socket's protection is that of the operating system and the Codex installation; the panel does not change it.

If Codex Desktop uses an embedded server without a shared socket, the panel shows **non disponibile** (not available). Having saved chats in the same account does not show that another process can receive their live events. `daemon start` requires a click on **Avvia server locale** and a complete official package. No automatic `bootstrap`, `restart` or login is run. A broken connection needs a new explicit link; messages are not resent automatically.

On 26 November the complete official package was prepared and a local daemon was started: the bridge really connects, verifies ChatGPT access and reads the quotas. The Desktop app already open uses its embedded server: **its active GUI chats remain separate from this bridge**. No supported public setting or procedure was found to move the running Windows GUI to the same local daemon. The documented `/daemon` command belongs to the CLI, not to the Desktop composer. Starting a new daemon or simply reopening the app does not show that those chats become shared. The panel does not show a fake dashboard.

For repeatable preparation and the headless commands see [CODEX-SHARED-SERVER.md](CODEX-SHARED-SERVER.md). The launcher has a 20-second timeout, output limited to 64 KiB, and checks the JSON result and the canonical socket. Cancelling ends only the owned launcher: if the daemon has already started, it stays active. Closing the panel stops neither the daemon nor the other clients. A start that times out needs checking, with no restarts.

### Tools connected to the development chat

On 26 November 2026 the Codex tools available to the assistant in this chat were checked, without using the desktop: `list_threads` and `get_usage_limits` read the list of chats and the current account's limits respectively. These reads work even when the external bridge does not find the shared socket. The private data returned is not included in the repository or the package.

This access belongs to the environment that hosts the assistant: it gives the Rust program no reusable endpoint or credentials. No supported public link was found through which NotchLite could call those tools on its own. Checking the reads here is therefore not the same as connecting the panel to Desktop chats. No messages or replies were sent to real chats during this check.

The protocol can be used when the thread already lives on a supported shared local daemon. The CLI documents `--remote unix://<path>` to connect explicitly to that server; this describes a CLI client, not a migration of existing Desktop chats. NotchLite does not run it.

To open a chat in the original app, `codex://threads/<thread-id>` is documented (technical thread ID). It is a navigation link: it does not subscribe the bridge or send messages. An unknown ID requires opening the app in general, without building an arbitrary path.

## Data shown

After `initialize`, `account/read` is run with `refreshToken: false`. Actions require a ChatGPT account and the OpenAI provider: API keys and other providers are not a fallback. The account's identifying data is not copied into the panel's state. Changing account invalidates requests, pending replies and the connection's catalogue.

**Nuova chat** requires an existing local folder with an absolute path. `thread/start` sets sandbox `read-only`, policy `untrusted`, reviewer `user` and provider `openai`. The ACK must confirm these policies, otherwise sending stays blocked for that chat in the current connection. The click only creates the chat: the first message requires **Send**. Read-only does not mean that Codex has no tools: later turns follow the policies of the official client; NotchLite grants no automatic authorisations.

The protocol runs `initialize`/`initialized`, then reads the IDs already loaded with `thread/loaded/list` and the metadata with `thread/read`. For IDs returned as loaded it uses `thread/resume` with the ID only and `excludeTurns: true`: this subscribes to events and can replay questions still pending on the same server. It does not change sandbox, model, instructions or permission policies. It then reads only the last turn to get an initial preview. The "already loaded" check is a snapshot: the protocol offers no atomic `resumeOnlyIfLoaded` option, and the daemon may unload an inactive chat between list and resume.

States, completions and text come from `thread/status/changed`, `turn/*` and `item/agentMessage/*`. Tokens are the counters reported by `thread/tokenUsage/updated`. The quota is only the provider's value in `account/rateLimits/read` and the related notifications: a missing field stays unavailable. Account quota, thread tokens and process RAM/CPU are different measures; this bridge does not invent RAM usage per chat. A completed turn indicates the protocol's state, not an independent check of the agent's work.

Loaded chats are refreshed every 5 seconds, the quota every 15 seconds. Panel limits: 32 chats, 2 KiB text preview, 32 pending requests, 3 questions per request, 32 options per question. Option text that cannot be shown without altering its value must be answered in the Codex app. Events over 512 KiB close the connection with an explicit error. NotchLite keeps no copy of the history on disk.

## Replies and follow-ups

A human question is an `item/tool/requestUserInput` with its own RPC ID. The reply uses that ID and the map of question IDs, without creating a new turn. Each action carries an `AnswerKey`: connection epoch, RPC ID, thread and turn. The key is checked at the click and again in the worker; `serverRequest/resolved` or completion of the turn removes it. A reply to an old connection is not reused after reconnecting, even if the server reuses a numeric ID.

The bridge does not run tool requests and does not approve permissions. For requests to execute or modify files it can only send **Rifiuta** (Decline), on an explicit click; other operations require opening Codex. No session approvals or persistent rules are granted. A secret question stays marked `is_secret` so the panel can mask its input.

A follow-up requires a click and a chat displayed as inactive. It uses `thread/queue/add` with a unique message identifier, followed by `thread/queue/start`, which on the server uses `StartIfIdleSubmission`. If another client has started a turn in the meantime, the message stays queued on the PC. `turn/start` is not used as a fallback, because that method can steer an active turn. An error after sending does not trigger a retry, to avoid duplicates; the panel suggests checking the queue in Codex. Until the first send is confirmed or fails, only one follow-up per chat may be in progress: a second click shows **Invio già in corso** (Already sending). The guard also applies between queueing and starting; it does not compare message text, so a later explicit send with the same text remains possible. The queue methods are experimental: on incompatible servers, sending shows an error and must continue in the original app.

## Stopping and limits of the checks

The bridge is created when the panel asks for it. A synchronous command queue holds at most 16 actions. One worker handles protocol and deadlines; a small writer with a queue of four 4096-byte blocks keeps stalled pipes from blocking reads or deadline checks. The worker's watchdog interrupts writes stuck for 5 seconds; a 5-second handshake and 45 seconds without any reply end the connection. Closing and Drop end only the owned proxy and wait for the workers to exit. The daemon and the Codex chats keep running.

The model tests use only synthetic JSON messages: expired keys, requests already resolved, matching of replies, queueing without steering, declining without auto-approval, and text/quota limits. The bridge's unit tests do not start the CLI or connect to real chats. Headless tests of the real connection were run separately; results and limits are in the [current record](review/iteration-8/VALIDATION.json). No desktop, GUI or audio capture was run.

## Audio and the OpenAI subscription

The CLI's experimental schema includes `thread/realtime/start`, `appendAudio`, `appendText` and `stop`; it also includes `outputModality: text`. This does not show that the ChatGPT subscription alone enables the path. In the official source examined, the realtime WebSocket transport requires an API key and returns an error when it does not find one; the upstream comment explicitly notes the current limit for ChatGPT/SIWC sessions. The WebRTC branch is not evidence of entitlement on the user's account.

Codex realtime can also forward handoffs to the chat's normal agent. `includeStartupContext: false`, a prompt and text output are not a technical block on tools. This bridge does not implement realtime, does not read `OPENAI_API_KEY`, does not capture audio and does not start an API provider with separate charges as a fallback for the requested subscription.

## Sources and reproducibility

Only `codex --version`, `--help`, the help of `app-server`, `proxy`, `daemon` and `queue`, and local generation of the stable/experimental schemas were run. Signatures were compared with the schemas generated by the installed CLI. The following sources are official upstream; current upstream code may differ from the installed alpha binary.

- [App-server documentation](https://learn.chatgpt.com/docs/app-server).
- [Deep links to Desktop chats](https://learn.chatgpt.com/docs/app/commands#deeplinks).
- [Developer commands, separate for Desktop and CLI](https://learn.chatgpt.com/docs/developer-commands).
- [Codex source pinned for the check](https://github.com/openai/codex/tree/af71942309704997f4bdc86c020717646423c080).
- [Official control socket path](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/app-server-transport/src/transport/mod.rs#L56).
- [Raw stdio proxy](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/cli/src/app_server_proxy.rs).
- [Windows daemon and fallback to the embedded server](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/app-server-daemon/README.md).
- [Replay of pending requests](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/app-server/src/request_processors/thread_lifecycle.rs#L1360).
- [Queue, and start only if idle](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/app-server/src/request_processors/thread_queue_processor.rs#L200).
- [Realtime WebSocket authentication](https://github.com/openai/codex/blob/af71942309704997f4bdc86c020717646423c080/codex-rs/core/src/realtime_conversation.rs#L2488).
- [Using the plan for open source apps: it does not give access to ChatGPT conversations](https://developers.openai.com/siwc/token-sharing-open-source).

The internal chat-reading tools available in the Codex development environment are not an API to redistribute with NotchLite. The product uses only the public app-server protocol described above.
