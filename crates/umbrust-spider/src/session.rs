use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::Fetcher;

#[derive(Clone)]
pub struct SessionManager {
    fetchers: Arc<RwLock<HashMap<String, Arc<dyn Fetcher>>>>,
    default_session: String,
}

impl SessionManager {
    pub fn new(default_session: impl Into<String>, default_fetcher: Arc<dyn Fetcher>) -> Self {
        let def_name = default_session.into();
        let mut map = HashMap::new();
        map.insert(def_name.clone(), default_fetcher);

        Self {
            fetchers: Arc::new(RwLock::new(map)),
            default_session: def_name,
        }
    }

    pub fn register_session(&self, session_id: impl Into<String>, fetcher: Arc<dyn Fetcher>) {
        let mut write_lock = self.fetchers.write();
        write_lock.insert(session_id.into(), fetcher);
    }

    pub fn get_fetcher(&self, session_id: Option<&str>) -> Result<Arc<dyn Fetcher>, UmbrustError> {
        let read_lock = self.fetchers.read();
        let target_id = session_id.unwrap_or(&self.default_session);

        read_lock.get(target_id).cloned().ok_or_else(|| {
            UmbrustError::Spider(format!("Session '{target_id}' not found in registry"))
        })
    }
}
