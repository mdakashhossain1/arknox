use async_trait::async_trait;
use axum::{
    middleware::{from_fn, from_fn_with_state},
    Router,
};
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
    environment::Environment,
    storage::{drivers, Storage},
    task::Tasks,
    Result,
};
use migration::Migrator;
use std::{path::Path, sync::Arc};

#[allow(unused_imports)]
use crate::{
    controllers, http_cache, identity,
    initializers::rate_limit,
    input_guard,
    models::_entities::{exchange_rates, staff, users},
    origin,
    platform::during_maintenance,
    settings::Settings,
    tasks,
    workers::jobs::JobWorker,
};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        Box::pin(create_app::<Self, Migrator>(mode, environment, config)).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        let settings = Settings::load(&ctx.config)?;
        settings.check(&ctx.environment)?;
        settings.check_queue(&ctx.environment, ctx.config.queue.is_some())?;
        identity::configure_hashing(&settings.password_hashing);
        // Tests keep uploaded files in memory; other environments take `storage:` from
        // their configuration.
        if ctx.environment == Environment::Test {
            let storage = Storage::single(drivers::mem::new());
            return Ok(ctx.into_builder().storage(Arc::new(storage)).build());
        }
        Ok(ctx)
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![])
    }

    fn routes(ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(rate_limit::apply_reads(ctx, controllers::auth::routes()))
            .add_route(rate_limit::apply(ctx, controllers::auth::guarded_routes()))
            .add_route(rate_limit::apply(ctx, controllers::auth::login_routes()))
            .add_routes(controllers::auth::account_routes(ctx))
            .add_routes(controllers::oauth::account_routes(ctx))
            .add_route(controllers::tour::routes())
            .add_route(rate_limit::apply_coded(
                ctx,
                controllers::tour::guarded_routes(),
            ))
            .add_route(controllers::platform::routes())
            .add_route(controllers::content::routes())
            .add_route(rate_limit::apply_coded(ctx, controllers::oauth::routes()))
            .add_route(rate_limit::apply_coded(
                ctx,
                controllers::oauth::one_tap_routes(),
            ))
            .add_route(rate_limit::apply_coded(
                ctx,
                controllers::oauth::guarded_routes(),
            ))
            // Client routes answer `maintenance` while maintenance mode is on; sign-in,
            // the account, staff routes and webhooks stay open.
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_reads(ctx, controllers::organizations::routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::organizations::guarded_routes()),
            ))
            .add_route(during_maintenance(ctx, controllers::members::routes()))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::members::guarded_routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::members::invitation_routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_reads(ctx, controllers::billing::routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_reads(ctx, controllers::hosting::routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_reads(ctx, controllers::kyc::routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::kyc::guarded_routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::billing::guarded_routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_orders(
                    ctx,
                    rate_limit::apply_coded(ctx, controllers::billing::order_routes()),
                ),
            ))
            .add_route(during_maintenance(ctx, controllers::attention::routes()))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::attention::guarded_routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::quotation_link::routes()),
            ))
            .add_route(rate_limit::apply_coded(ctx, controllers::contact::routes()))
            .add_route(rate_limit::apply_reads(
                ctx,
                controllers::receipt_check::routes(),
            ))
            .add_route(controllers::store::public_routes())
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_reads(ctx, controllers::store::routes()),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_coded(ctx, controllers::store::guarded_routes()),
            ))
            .add_route(rate_limit::apply_coded(
                ctx,
                controllers::store::download_routes(),
            ))
            .add_route(during_maintenance(
                ctx,
                rate_limit::apply_api_keys(ctx, controllers::api_key_auth::routes()),
            ))
            .add_route(rate_limit::apply_api_keys(ctx, controllers::mcp::routes()))
            .add_routes(controllers::admin::routes(ctx))
            .add_route(controllers::internal::routes())
            .add_route(controllers::webhooks::routes())
    }
    async fn after_routes(router: Router, ctx: &AppContext) -> Result<Router> {
        let origin = Arc::new(origin::OriginGuard::from_settings(&Settings::load(
            &ctx.config,
        )?));
        Ok(router
            .layer(from_fn(input_guard::guard))
            .layer(from_fn_with_state(origin, origin::guard))
            .layer(from_fn(http_cache::no_store_by_default)))
    }

    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(JobWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
        tasks.register(tasks::billing_autopay::BillingAutopay);
        tasks.register(tasks::jobs::Jobs);
        tasks.register(tasks::content_due::ContentDue);
        tasks.register(tasks::exchange_rates::ExchangeRates);
        tasks.register(tasks::staff_owner::StaffOwner);
        tasks.register(tasks::user_create::UserCreate);
        tasks.register(tasks::user_delete::UserDelete);
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, users::Entity).await?;
        truncate_table(&ctx.db, staff::Entity).await?;
        truncate_table(&ctx.db, exchange_rates::Entity).await?;
        Ok(())
    }
    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        Ok(())
    }
}
