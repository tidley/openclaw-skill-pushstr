---
name: pushstr
description: Send Nostr giftwrapped DMs (NIP-59/NIP-17 style) and upload attachments to Blossom using the bundled Pushstr Rust core. Use when you need to: (1) send a giftwrap DM to an npub/hex pubkey, (2) upload a file to a default Blossom server (encrypted for recipient) and send the descriptor/URL, or (3) run a quick end-to-end smoke test of NIP-59 + Blossom.
---

# Pushstr (giftwrap DM + Blossom)

Use the bundled script:

- `scripts/pushstr.sh`

It builds (if needed) and runs the included Rust CLI at `rust/pushstr_rust`.

## Setup

Set the sender identity via env var:

- `export PUSHSTR_NSEC='nsec1...'`

(Do not commit secrets. Prefer shell env or your host secret manager.)

## Common commands

### Send a giftwrapped DM

```bash
skill/pushstr/scripts/pushstr.sh dm-send --to <npub|hex> --text "hello"
```

### Upload encrypted attachment to Blossom

```bash
skill/pushstr/scripts/pushstr.sh blossom-upload-encrypted --to <npub|hex> --file ./pic.png --mime image/png
```

### Send giftwrapped DM with encrypted attachment

```bash
skill/pushstr/scripts/pushstr.sh dm-send-with-attachment --to <npub|hex> --text "see attached" --file ./pic.png --mime image/png
```

## Notes

- Uses Pushstr’s giftwrap implementation (nostr-sdk with nip44+nip59).
- Uses Pushstr’s Blossom auth-event upload flow (kind 24242 + Authorization: `Nostr <base64(event)>`).
- Default Blossom server is whatever Pushstr Rust core is configured to use.
