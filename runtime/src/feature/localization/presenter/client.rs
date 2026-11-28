use std::collections::HashMap;
use std::sync::Arc;

use crate::feature::localization::domain::repository::LocalizationRepository;
use crate::feature::localization::presenter::state_manager::LocalizationStateManager;

#[derive(uniffi::Object)]
pub struct LocalizationClient {
    repository: Arc<dyn LocalizationRepository>,
}

impl LocalizationClient {
    pub(crate) fn create(repository: Arc<dyn LocalizationRepository>) -> Arc<Self> {
        return Arc::new(Self { repository });
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl LocalizationClient {
    pub fn state_manager(&self) -> Arc<LocalizationStateManager> {
        return LocalizationStateManager::new(self.repository.clone());
    }

    pub async fn set_language(&self, language_code: String, fallback: String) {
        let resolved = self.repository.resolve(&language_code, &fallback).await;
        self.repository.set_language_code(&resolved);
        let _ = self.repository.load(&resolved).await;
        let repository = self.repository.clone();
        tokio::spawn(async move {
            let _ = repository.sync(&resolved).await;
        });
    }

    pub fn translate(&self, key: String, values: HashMap<String, String>) -> Option<String> {
        return self.repository.translate(&key, &values);
    }
}
