# Security policy

## Supported versions

Only the latest `main` is supported. There are no long-lived release branches yet.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Use GitHub's private vulnerability reporting: **Security** tab → **Report a vulnerability**. If that is not
available on the repository, contact the maintainer ([@PabloGonSan8](https://github.com/PabloGonSan8)) through GitHub
and ask for a private channel before sharing details.

Include:

- what an attacker can do;
- the steps to reproduce it;
- the affected route, file or script;
- the version or commit.

You will get an acknowledgement as soon as possible. This is a hobby project, so there is no bug bounty.

## Threat model

SlabDeck is a **local** tool. The intended trust boundary is the Windows user session:

- `slabdeck.exe` listens on `127.0.0.1:8765` only. There is no LAN listener and no cloud service.
- The tablet reaches the server through `adb reverse tcp:8765 tcp:8765` over USB.
- The tablet sends **button indices**, never commands. The server looks the button up in the local `deck.json` and
  runs its steps.
- Non-`GET` requests with a foreign `Origin` are rejected with `403`; `PUT /config` additionally checks `Host` and
  `Origin`, because a saved deck can execute commands.
- Anything that can run code as your Windows user can already do more than the deck. A local process calling
  `/press` or `/notify` is **by design**, not a vulnerability.

## In scope

- Bypassing the same-origin / `Host` checks to make a website press keys or write `deck.json`.
- Making the tablet execute a command that is not in the local `deck.json`.
- Reading files outside the deck folder through `/lol/dd/...` or any other route.
- Exposing the server beyond `127.0.0.1` (for example, binding to all interfaces).
- Leaking `discord.json`, `discord-token.json`, `.env` or the Discord token through logs, responses or the UI.
- A script that deletes or modifies files outside its documented scope.

## Out of scope

- A malicious `deck.json` or a malicious button: the file is trusted configuration.
- Malicious local software or a compromised Windows account.
- Physical access to the tablet or the PC.
- Discord RPC and Logitech G HUB internals: they are undocumented APIs that may change without notice.
- Denial of service against your own machine by sending many requests locally.
- Vulnerabilities in third-party dependencies that do not affect SlabDeck's usage. Report them upstream.

## Secrets

These files are personal and gitignored:

| File | Contents |
|---|---|
| `deck.json`, `deck.json.bak` | Your pages, buttons and possibly local paths |
| `discord.json` | Discord application client id and secret |
| `discord-token.json` | Discord OAuth token |
| `.env` | Local environment values |
| `lol-skills.json` | Learned skill orders |
| `lol-cache/`, `backup/`, `build/`, `target/` | Local caches and build output |

If a secret was ever committed, pasted into an issue, shown in a screenshot or shared, **rotate it**:

- Discord: Developer Portal → your app → **Reset Secret**, and remove `discord-token.json` so the deck authorizes
  again.
- Any other token: revoke it at the source and create a new one.

Before publishing a fork, run a quick check:

```powershell
git status --ignored
git grep -n -i "client_secret\|token\|password\|api_key"
```

and confirm that the matches are documentation placeholders, not real values.
