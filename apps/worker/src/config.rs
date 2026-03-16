use serde_derive::Deserialize;

#[derive(Deserialize)]
pub struct WorkerSettings {
    pub database_url: String,
    pub openai_model: String,
    pub openai_endpoint: String,
    pub openai_api_key: Option<String>,
}

pub(crate) fn get_settings() -> Result<WorkerSettings, config::ConfigError> {
    let settings = config::Config::builder()
        .add_source(config::File::with_name("config.toml").format(config::FileFormat::Toml))
        .add_source(config::Environment::default())
        .build()
        .expect("Failed to load configuration");

    settings.try_deserialize::<WorkerSettings>()
}