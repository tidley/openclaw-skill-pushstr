mod frb_generated; /* AUTO INJECTED BY flutter_rust_bridge. */
mod api;

// Re-export the API so the CLI can call into the same crate.
pub use api::{
    init_nostr,
    send_gift_dm,
    send_legacy_gift_dm,
    send_dm,
    encrypt_media,
    upload_media_unencrypted,
    decrypt_media,
    fetch_recent_dms,
    wait_for_new_dms,
    get_npub,
    generate_new_key,
};
