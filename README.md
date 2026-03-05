# openclaw-skill-pushstr

OpenClaw skill for sending **giftwrapped Nostr DMs** (NIP-59 / kind 1059) and uploading **encrypted attachments to Blossom** using Pushstr’s Rust core.

## Contents

- `skill/pushstr/` — the packaged OpenClaw skill (`SKILL.md`, scripts, and embedded Rust source)

## Quick start (local)

```bash
export PUSHSTR_NSEC='nsec1...'

# Send giftwrap DM
skill/pushstr/scripts/pushstr.sh dm-send --to <npub|hex> --text "hello"

# Send DM with encrypted attachment via default Blossom server
skill/pushstr/scripts/pushstr.sh dm-send-with-attachment --to <npub|hex> --text "see attached" --file ./pic.png --mime image/png
```

## Packaging

```bash
python3 ~/.nvm/versions/node/v*/lib/node_modules/openclaw/skills/skill-creator/scripts/package_skill.py \
  skill/pushstr ./dist
```

Produces: `dist/pushstr.skill`

## Notes

- This repo vendors the minimal Pushstr Rust core needed for messaging + Blossom.
- License: TBD (pushstr upstream currently has no LICENSE file). Add an explicit license before publishing widely.
