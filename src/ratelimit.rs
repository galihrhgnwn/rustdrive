use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    inner: Mutex<HashMap<String, Window>>,
}

struct Window {
    count: u32,
    reset_at: Instant,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
        }
    }

    /// Returns true if the request passes the limit for `key`.
    pub fn allow(&self, key: &str, limit: u32, window: Duration) -> bool {
        let mut m = self.inner.lock().unwrap();
        let now = Instant::now();
        m.retain(|_, w| w.reset_at > now);
        let w = m.entry(key.to_string()).or_insert_with(|| Window {
            count: 0,
            reset_at: now + window,
        });
        if w.reset_at <= now {
            w.reset_at = now + window;
            w.count = 0;
        }
        if w.count >= limit {
            return false;
        }
        w.count += 1;
        true
    }
}
