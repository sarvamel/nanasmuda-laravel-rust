use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use nanasmuda_laravel::NanasmudaServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(NanasmudaServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
            });
        })
}

async fn home() -> &'static str {
    "nanasmuda playground"
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::testing::prelude::*;

    fn create() -> Application {
        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
            .refresh_database()
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_home_route_responds(app: Application) {
        app.get("/").await.assert_ok().assert_see("nanasmuda playground");
    }

    #[laravel::test(app = create)]
    async fn the_package_commands_run(app: Application) {
        app.command("nanasmuda:coupon:create SAVE10 --percent 10")
            .await
            .assert_successful()
            .assert_error_output_contains("Created coupon `SAVE10`");

        app.command("nanasmuda:coupon:list")
            .await
            .assert_successful()
            .assert_output_contains("SAVE10");
    }
}
