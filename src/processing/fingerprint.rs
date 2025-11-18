use crate::types::SentryEvent;

/// Generate fingerprint for event grouping
pub fn generate_fingerprint(event: &SentryEvent) -> String {
    // TODO: Implement sophisticated fingerprinting algorithm
    // For now, use the built-in fingerprint from the event
    if let Some(ref fingerprint) = event.fingerprint {
        fingerprint.join(":")
    } else {
        // Default fingerprint if none provided
        "default".to_string()
    }
}
