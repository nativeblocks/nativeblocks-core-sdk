use crate::library::net::BinaryFormat;

pub(super) const GATEWAY_LOCALIZATION: &str = "localizations";
pub(super) const GATEWAY_LOCALIZATION_PRODUCTION: &str = "localizationsProduction";
pub(super) const GATEWAY_LOCALIZATION_PRODUCTION_CHECKSUM: &str = "localizationProductionChecksum";

pub(super) const PARAM_LANGUAGE_CODE: &str = "languageCode";

pub(super) const BINARY_FORMAT: BinaryFormat = BinaryFormat {
    magic: *b"NBXL",
    version: 1,
};

// Android's Locale.language returns the old ISO 639 codes on API 34 and below, and on newer devices
// for apps targeting SDK 34 or lower ("iw" for Hebrew).
const DEPRECATED_LANGUAGES: [(&str, &str); 3] = [("iw", "he"), ("in", "id"), ("ji", "yi")];

// The server matches the code exactly ("en-US"), so only the deprecated language subtag is replaced.
pub(super) fn normalize(language_code: &str) -> String {
    let (language, region) = match language_code.split_once('-') {
        Some((language, region)) => (language, Some(region)),
        None => (language_code, None),
    };
    let language = DEPRECATED_LANGUAGES
        .iter()
        .find(|(old, _)| *old == language)
        .map_or(language, |(_, current)| current);
    return match region {
        Some(region) => format!("{language}-{region}"),
        None => language.to_string(),
    };
}

pub(super) fn dev_key(language_code: &str) -> String {
    return format!("LOCALIZATION_DEV::{}", normalize(language_code));
}

pub(super) fn prod_key(language_code: &str) -> String {
    return format!("LOCALIZATION_PROD::{}", normalize(language_code));
}

pub(in crate::feature::localization) mod error_code {
    pub(in crate::feature::localization) const LOCALIZATION_NOT_CACHED: &str = "NB0201";
    pub(in crate::feature::localization) const LOCALIZATION_PRODUCTION_SYNC: &str = "NB0202";
    pub(in crate::feature::localization) const LOCALIZATION_DEV_SYNC: &str = "NB0203";
    pub(in crate::feature::localization) const LOCALIZATION_CHECKSUM: &str = "NB0204";
}

pub(in crate::feature::localization) mod message {
    pub(in crate::feature::localization) const LOCALIZATION_NOT_CACHED: &str =
        "Please make sure internet connection is available";
}
