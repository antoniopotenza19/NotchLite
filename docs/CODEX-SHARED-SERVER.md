# Shared local Codex server

Checked: 26 November 2026, Windows x64, official CLI `0.171.0-alpha.13.2`.

The chosen solution is the **official Codex daemon**, started explicitly. NotchLite and the CLI can use the same local server; closing the panel must not end its chats. This does not migrate chats already active in the server embedded in Codex Desktop. Seeing the same saved conversations does not show that the GUI's events are shared.

## Verified package

The `codex.exe` included in the Desktop package recognises the commands but, in this installation, `daemon start` refused to start because a complete recognised local package was missing. The check was not bypassed by building manifests or copying helpers by hand.

The [complete package of the same version](https://github.com/openai/codex/releases/tag/rust-v0.171.0-alpha.13.2) was downloaded and extracted only in the work folder:

- Asset: `codex-package-x86_64-pc-windows-msvc.tar.gz`, 215,183,225 bytes.
- [Official download](https://github.com/openai/codex/releases/download/rust-v0.171.0-alpha.13.2/codex-package-x86_64-pc-windows-msvc.tar.gz).
- SHA-256 verified before extraction: `6d3be3ea2e3f759f77f23b543ee882aae6433dc6a6cd260788c2e8793d616eac`.
- Extracted CLI: `codex-cli 0.171.0-alpha.13.2`; SHA-256 of the executable: `3b0b6d91b32a43b6e708a200445a7dff190b0116009ca29c3bca3623a1bbb69e`.
- Source of the tag: commit `ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69`.

The layout includes `codex-package.json`, `bin/codex.exe`, `bin/codex-code-mode-host.exe`, `codex-path/rg.exe` and the Windows helpers under `codex-resources/`. It is the layout required by the [upstream validator](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server-daemon/src/prepare_install.rs), not just the CLI binary.

The reproducible local script is `work/iteration-8/setup-cli-package.ps1`, relative to the root of the development chat. It checks the digest, names and types of the archive entries, manifest, helpers and `--version`; it does not start servers, login or installers. The metadata is in `work/iteration-8/setup-cli-metadata.json`. The global PATH was not changed.

## Explicit start

From the root of the repository, the public helper downloads the pinned package and checks SHA-256, archive, manifest, helpers and version. Starting requires the explicit option:

```powershell
.\tools\Setup-CodexSharedServer.ps1 -Start
```

Without `-Start` it only prepares and verifies the package, and prints the CLI's path. The default destination is `%LOCALAPPDATA%\NotchLite\codex-setup`; `-DestinationRoot` can choose another absolute local folder. This helper is launched by hand: NotchLite's normal startup downloads no dependencies.

From the portable folder that contains `notchlite.exe`, the headless checks are:

```powershell
.\notchlite.exe --codex-server-start | Out-Host
.\notchlite.exe --codex-connect-check | Out-Host
```

The first starts the official daemon or detects one already running. The second really connects the Bridge and checks the ChatGPT account and the availability of the limits, without starting a turn or sending messages. Both end before the GUI, the profile or COM is initialised. A result showing only that the socket is present (`--codex-check`) remains separate from this real connection.

CLI resolution prefers the package managed under `CODEX_HOME/packages/app-server-daemon/current/bin/codex.exe`, then the standalone one if any, before the Desktop alias. For a diagnosis with an explicitly chosen executable, `--codex-cli <absolute-path>` is available.

The authentication method check must indicate ChatGPT, to respect the choice of the subscription. Reading or copying tokens or API keys is not needed. CLI authentication is handled by the official client; `CODEX_HOME` is not changed to create a second identity. No automatic login, logout or migration is run. The [official authentication modes](https://learn.chatgpt.com/docs/auth#openai-authentication) distinguish access through a subscription from pay-as-you-go use with an API key.

The first successful start may copy the package to the user directory `CODEX_HOME/packages/app-server-daemon/` and create the daemon's state. This is an explicit local change by the official manager, separate from simply extracting under `work/`. It is not a Windows service or an automatic start at login configured by NotchLite.

In the coordinator's real test, `start` returned state `started`; the versions of CLI, managed package and server matched `0.171.0-alpha.13.2`. The manager selected `packages/app-server-daemon/current/bin/codex.exe` and the canonical socket `app-server-control/app-server-control.sock` in the normal Codex home. No PID, chat data or credential is published here.

To check the authentication method with that CLI by hand, without opening credential files:

```powershell
$codexStateRoot = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $env:USERPROFILE '.codex' }
$codexCli = Join-Path $codexStateRoot 'packages/app-server-daemon/current/bin/codex.exe'
& $codexCli login status
```

## Connecting the clients

The [official Unix transport](https://learn.chatgpt.com/docs/app-server#protocol) uses WebSocket over a local socket. NotchLite's Bridge uses the official proxy:

```text
codex.exe app-server proxy --sock <canonical-socket>
```

The CLI can be pointed explicitly at the same server:

```powershell
$projectDir = (Get-Location).Path
& $codexCli --remote unix:// -C $projectDir
# Alternatively, the terminal session centre:
& $codexCli agents --remote unix://
```

These last commands open terminal clients: they were not run while preparing the package. The [official CLI arguments](https://learn.chatgpt.com/docs/developer-commands) distinguish the `--remote` connection from the embedded server. Chats must live on the shared server to receive its events and questions; no restart of Desktop or access to its databases is used to simulate it.

On Windows the socket's canonical path must fit the AF_UNIX limit of 107 usable bytes. Do not use a short junction to hide a resolved path that is too long. In this test the normal canonical path was usable, so no alternative socket or TCP/LAN listener was introduced.

## Ownership and stopping

The daemon manages its own state and process identity. NotchLite owns only its client/proxy: when the panel closes it must release those and leave the server and the other clients active. `start` is idempotent; a server found already running does not become a process to end because the dashboard is closed.

To stop the shared server on purpose:

```powershell
& $codexCli app-server daemon stop
```

Stopping affects all clients and may interrupt active work: it is not part of closing the panel normally. No automatic `restart`, `update`, `bootstrap` or enabling of remote control is planned. The alpha version is not a stable/latest channel according to upstream logic; that is not a promise of no network access or updates for every future configuration. See the [official daemon lifecycle](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server-daemon/README.md).

## Real tests run

The coordinator checked, without GUI or audio:

- Official start `started`, then idempotent detection `alreadyRunning`.
- `notchlite.exe --codex-server-start`: shared server available.
- `notchlite.exe --codex-connect-check`: real connection, ChatGPT account and limits available.
- The final end-to-end test succeeded with one test chat and two prompts: a first turn prepares the chat, then a second turn checks sharing with both clients already subscribed. Both saw the same chat, reply, completion and token usage metadata; recovering the first turn's completion from the history also succeeded. The check did not open a GUI.

IDs, prompt content, reply, token values and credentials are not published. The test concerns a chat on the new shared server; chats already active in the Desktop GUI were not connected or migrated.

The end-to-end check can be repeated only through an explicit option and **creates a chat and sends two prompts, using the subscription's limits**. From a portable folder:

```powershell
$testWorkspace = Join-Path $env:TEMP ('NotchLite-codex-check-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testWorkspace | Out-Null
.\notchlite.exe --codex-self-test --workspace $testWorkspace | Out-Host
```

The explicit directory is dedicated to the test. Normal startup and the connection check do not create chats or messages. This result does not verify panel rendering, native input, behaviour on two monitors or audio capture; those tests remain separate.
