//! OpenCC service provider for Laravel Rust.
use laravel::{
    config::{Config, Env, Section},
    container::Registrar,
    foundation::ServiceProvider,
};
pub use overtrue_opencc::*;

#[derive(Clone, Section)]
pub struct OpenCCConfig {
    #[env("OPENCC_STRATEGY", default = "s2t")]
    pub strategy: String,
}

impl OpenCCConfig {
    pub fn build(&self) -> laravel::Result<OpenCC> {
        Ok(OpenCC::new(self.strategy.parse()?))
    }
}

pub struct OvertrueOpenCCServiceProvider;
impl ServiceProvider for OvertrueOpenCCServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| app.config().section::<OpenCCConfig>().build());
    }
}

pub async fn convert(text: &str) -> laravel::Result<String> {
    Ok(laravel::resolve::<OpenCC>().await?.convert(text))
}
