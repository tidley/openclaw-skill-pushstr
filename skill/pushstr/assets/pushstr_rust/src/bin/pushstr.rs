use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf};

// Reuse Pushstr Rust core API.
use pushstr_rust::{
    init_nostr, send_gift_dm, encrypt_media,
};

#[derive(Parser)]
#[command(name = "pushstr", version, about = "Pushstr CLI for OpenClaw skill (giftwrap DMs + Blossom)")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send a giftwrapped DM (NIP-59 giftwrap, kind 1059) containing the given text.
    DmSend {
        /// Recipient (npub or hex)
        #[arg(long)]
        to: String,
        /// Message text (plain)
        #[arg(long)]
        text: String,
        /// Nostr secret key (nsec). If omitted, read from env PUSHSTR_NSEC.
        #[arg(long, env = "PUSHSTR_NSEC")]
        nsec: String,
    },

    /// Upload a file to Blossom encrypted for the recipient (AES-GCM + conversation key) and print JSON descriptor.
    BlossomUploadEncrypted {
        /// Recipient (npub or hex)
        #[arg(long)]
        to: String,
        /// Path to file
        #[arg(long)]
        file: PathBuf,
        /// MIME type
        #[arg(long)]
        mime: String,
        /// Optional filename override
        #[arg(long)]
        filename: Option<String>,
        /// Nostr secret key (nsec). If omitted, read from env PUSHSTR_NSEC.
        #[arg(long, env = "PUSHSTR_NSEC")]
        nsec: String,
    },

    /// Upload encrypted attachment to Blossom and send a giftwrapped DM with a human URL + Pushstr descriptor block.
    DmSendWithAttachment {
        /// Recipient (npub or hex)
        #[arg(long)]
        to: String,
        /// Optional message text to include before the attachment
        #[arg(long, default_value = "")]
        text: String,
        /// Path to file
        #[arg(long)]
        file: PathBuf,
        /// MIME type
        #[arg(long)]
        mime: String,
        /// Optional filename override
        #[arg(long)]
        filename: Option<String>,
        /// Nostr secret key (nsec). If omitted, read from env PUSHSTR_NSEC.
        #[arg(long, env = "PUSHSTR_NSEC")]
        nsec: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Command::DmSend { to, text, nsec } => {
            init_nostr(nsec).context("init_nostr failed")?;
            let event_id = send_gift_dm(to, text, true).context("send_gift_dm failed")?;
            println!("{{\"ok\":true,\"event_id\":\"{}\"}}", event_id);
        }
        Command::BlossomUploadEncrypted {
            to,
            file,
            mime,
            filename,
            nsec,
        } => {
            init_nostr(nsec).context("init_nostr failed")?;
            let bytes = fs::read(&file).with_context(|| format!("read file: {}", file.display()))?;
            let desc = encrypt_media(bytes, to, mime, filename).context("encrypt_media failed")?;
            println!("{}", serde_json::to_string(&desc)?);
        }
        Command::DmSendWithAttachment {
            to,
            text,
            file,
            mime,
            filename,
            nsec,
        } => {
            init_nostr(nsec).context("init_nostr failed")?;
            let bytes = fs::read(&file).with_context(|| format!("read file: {}", file.display()))?;
            let desc = encrypt_media(bytes, to.clone(), mime, filename).context("encrypt_media failed")?;
            let mut msg = String::new();
            if !text.trim().is_empty() {
                msg.push_str(text.trim());
                msg.push_str("\n\n");
            }
            // Human section.
            msg.push_str(&format!("Attachment: {} ({} bytes)\n{}\n\n", desc.filename.clone().unwrap_or_else(|| "attachment".to_string()), desc.size, desc.url));
            // Pushstr-only metadata block.
            msg.push_str("[pushstr:media]\n");
            msg.push_str(&serde_json::to_string(&desc)?);
            msg.push_str("\n[/pushstr:media]");

            let event_id = send_gift_dm(to, msg, true).context("send_gift_dm failed")?;
            println!("{{\"ok\":true,\"event_id\":\"{}\",\"url\":\"{}\"}}", event_id, desc.url);
        }
    }

    Ok(())
}
