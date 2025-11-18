use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Main event structure compatible with Sentry SDK
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentryEvent {
    /// Unique event identifier (UUID v4)
    #[serde(default = "generate_event_id")]
    pub event_id: String,
    
    /// Timestamp when the event occurred (ISO 8601)
    #[serde(default = "now")]
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// Platform identifier (e.g., "javascript", "python", "rust")
    pub platform: Option<String>,
    
    /// SDK information
    pub sdk: Option<SdkInfo>,
    
    /// Log level (error, warning, info, debug)
    #[serde(default)]
    pub level: Level,
    
    /// Logger name
    pub logger: Option<String>,
    
    /// Exception information
    pub exception: Option<ExceptionValues>,
    
    /// Stack trace (if not in exception)
    pub stacktrace: Option<Stacktrace>,
    
    /// Log message
    pub message: Option<String>,
    
    /// Event fingerprint for grouping
    pub fingerprint: Option<Vec<String>>,
    
    /// Tags (key-value pairs)
    #[serde(default)]
    pub tags: HashMap<String, String>,
    
    /// Extra context data
    #[serde(default)]
    pub extra: HashMap<String, serde_json::Value>,
    
    /// User context
    pub user: Option<User>,
    
    /// Request context
    pub request: Option<Request>,
    
    /// Contexts (runtime, os, device, etc.)
    #[serde(default)]
    pub contexts: HashMap<String, serde_json::Value>,
    
    /// Breadcrumbs (event trail)
    pub breadcrumbs: Option<Vec<Breadcrumb>>,
    
    /// Environment (production, staging, development)
    pub environment: Option<String>,
    
    /// Release version
    pub release: Option<String>,
    
    /// Server name
    pub server_name: Option<String>,
    
    /// Transaction name (for performance monitoring)
    pub transaction: Option<String>,
    
    /// Modules/dependencies
    pub modules: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Debug,
    Info,
    Warning,
    #[default]
    Error,
    Fatal,
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Level::Debug => write!(f, "debug"),
            Level::Info => write!(f, "info"),
            Level::Warning => write!(f, "warning"),
            Level::Error => write!(f, "error"),
            Level::Fatal => write!(f, "fatal"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExceptionValues {
    pub values: Vec<Exception>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exception {
    #[serde(rename = "type")]
    pub exception_type: String,
    pub value: Option<String>,
    pub module: Option<String>,
    pub stacktrace: Option<Stacktrace>,
    pub mechanism: Option<Mechanism>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mechanism {
    #[serde(rename = "type")]
    pub mechanism_type: String,
    pub handled: Option<bool>,
    pub data: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stacktrace {
    pub frames: Vec<StackFrame>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackFrame {
    pub filename: Option<String>,
    pub function: Option<String>,
    pub module: Option<String>,
    pub lineno: Option<u32>,
    pub colno: Option<u32>,
    pub abs_path: Option<String>,
    pub context_line: Option<String>,
    pub pre_context: Option<Vec<String>>,
    pub post_context: Option<Vec<String>>,
    pub in_app: Option<bool>,
    pub vars: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Option<String>,
    pub email: Option<String>,
    pub username: Option<String>,
    pub ip_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub url: Option<String>,
    pub method: Option<String>,
    pub headers: Option<HashMap<String, String>>,
    pub query_string: Option<String>,
    pub data: Option<serde_json::Value>,
    pub cookies: Option<String>,
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breadcrumb {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    #[serde(rename = "type")]
    pub breadcrumb_type: Option<String>,
    pub category: Option<String>,
    pub message: Option<String>,
    pub level: Option<Level>,
    pub data: Option<HashMap<String, serde_json::Value>>,
}

/// Internal representation of an incoming event for processing
#[derive(Debug, Clone)]
pub struct IncomingEvent {
    pub project_id: i32,
    pub public_key: String,
    pub event: SentryEvent,
    pub received_at: chrono::DateTime<chrono::Utc>,
}

/// Envelope format (Sentry's wire format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    pub headers: EnvelopeHeaders,
    pub items: Vec<EnvelopeItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeHeaders {
    pub event_id: Option<String>,
    pub dsn: Option<String>,
    pub sdk: Option<SdkInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeItem {
    pub headers: EnvelopeItemHeaders,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeItemHeaders {
    #[serde(rename = "type")]
    pub item_type: String,
    pub length: Option<usize>,
}

// Helper functions

fn generate_event_id() -> String {
    Uuid::new_v4().to_string().replace('-', "")
}

fn now() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}

impl SentryEvent {
    /// Generate a fingerprint for issue grouping
    /// This is a simplified version - Sentry's is more sophisticated
    pub fn generate_fingerprint(&self) -> String {
        use sha2::{Digest, Sha256};
        
        let mut hasher = Sha256::new();
        
        // If custom fingerprint is provided, use it
        if let Some(ref fp) = self.fingerprint {
            hasher.update(fp.join("::"));
            return format!("{:x}", hasher.finalize());
        }
        
        // Otherwise, generate based on exception/message
        if let Some(ref exc) = self.exception {
            if let Some(first) = exc.values.first() {
                hasher.update(&first.exception_type);
                if let Some(ref val) = first.value {
                    hasher.update(val);
                }
                
                // Include top stack frame for better grouping
                if let Some(ref st) = first.stacktrace {
                    if let Some(frame) = st.frames.last() {
                        if let Some(ref filename) = frame.filename {
                            hasher.update(filename);
                        }
                        if let Some(ref func) = frame.function {
                            hasher.update(func);
                        }
                    }
                }
            }
        } else if let Some(ref msg) = self.message {
            hasher.update(msg);
        } else {
            // Fallback to logger + platform
            if let Some(ref logger) = self.logger {
                hasher.update(logger);
            }
            if let Some(ref platform) = self.platform {
                hasher.update(platform);
            }
        }
        
        format!("{:x}", hasher.finalize())
    }
    
    /// Get the display title for this event
    pub fn get_title(&self) -> String {
        if let Some(ref exc) = self.exception {
            if let Some(first) = exc.values.first() {
                return format!(
                    "{}: {}",
                    first.exception_type,
                    first.value.as_deref().unwrap_or("(no message)")
                );
            }
        }
        
        if let Some(ref msg) = self.message {
            return msg.clone();
        }
        
        "Unknown Error".to_string()
    }
    
    /// Get the culprit (file:function where error occurred)
    pub fn get_culprit(&self) -> Option<String> {
        if let Some(ref exc) = self.exception {
            if let Some(first) = exc.values.first() {
                if let Some(ref st) = first.stacktrace {
                    if let Some(frame) = st.frames.last() {
                        let file = frame.filename.as_deref().unwrap_or("unknown");
                        let func = frame.function.as_deref().unwrap_or("unknown");
                        return Some(format!("{}:{}", file, func));
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_fingerprint() {
        let event = SentryEvent {
            event_id: "test123".to_string(),
            timestamp: chrono::Utc::now(),
            platform: Some("javascript".to_string()),
            level: Level::Error,
            message: Some("Test error".to_string()),
            ..Default::default()
        };
        
        let fp = event.generate_fingerprint();
        assert!(!fp.is_empty());
        
        // Same event should generate same fingerprint
        let fp2 = event.generate_fingerprint();
        assert_eq!(fp, fp2);
    }
}

// Default implementation for testing
impl Default for SentryEvent {
    fn default() -> Self {
        Self {
            event_id: generate_event_id(),
            timestamp: now(),
            platform: None,
            sdk: None,
            level: Level::Error,
            logger: None,
            exception: None,
            stacktrace: None,
            message: None,
            fingerprint: None,
            tags: HashMap::new(),
            extra: HashMap::new(),
            user: None,
            request: None,
            contexts: HashMap::new(),
            breadcrumbs: None,
            environment: None,
            release: None,
            server_name: None,
            transaction: None,
            modules: None,
        }
    }
}
