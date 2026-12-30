use laravel::foundation::Application;
use overtrue_laravel_opencc::*;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("OPENCC_STRATEGY", "S2TWP")])
        .with_providers(|providers| {
            providers.add(OvertrueOpenCCServiceProvider);
        })
        .create()
}

#[laravel::test(app=create)]
async fn uses_configured_strategy(app: Application) {
    let cc = app.resolve::<OpenCC>().await;
    assert_eq!(cc.strategy, Strategy::S2TWP);
    assert_eq!(cc.convert("服务器"), "伺服器");
    assert_eq!(convert("程序员").await.unwrap(), "程式設計師");
    assert!(
        OpenCCConfig {
            strategy: "unknown".into()
        }
        .build()
        .is_err()
    );
}
