use std::collections::HashMap;

use tokio::sync::watch;

use crate::feature::localization::domain::model::NativeLocalizationModel;
use crate::library::result::NBResult;

#[async_trait::async_trait]
pub(crate) trait LocalizationRepository: Send + Sync {
    async fn load(&self, language_code: &str) -> NBResult<NativeLocalizationModel>;

    async fn sync(&self, language_code: &str) -> NBResult<()>;

    async fn resolve(&self, language_code: &str, fallback: &str) -> String;

    fn set_language_code(&self, language_code: &str);

    fn language_code(&self) -> watch::Receiver<Option<String>>;

    fn translate(&self, key: &str, values: &HashMap<String, String>) -> Option<String>;
}
