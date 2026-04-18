use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use sea_orm::Database;

use multivendor_ecommerce::{
    adapters::http::{routes, AppState},
    application::use_cases::{
        order_use_cases::OrderUseCases,
        payment_use_cases::PaymentUseCases,
        product_use_cases::ProductUseCases,
        user_use_cases::UserUseCases,
        vendor_use_cases::VendorUseCases,
    },
    infrastructure::{
        config::AppConfig,
        database::repositories::{
            order_repository_impl::OrderRepositoryImpl,
            payment_repository_impl::PaymentRepositoryImpl,
            product_repository_impl::ProductRepositoryImpl,
            user_repository_impl::UserRepositoryImpl,
            vendor_repository_impl::VendorRepositoryImpl,
        },
        payment::stripe_gateway::StripeGateway,
    },
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Bootstrap 
    dotenv::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("multivendor_ecommerce=debug".parse()?)
                .add_directive("actix_web=info".parse()?),
        )
        .init();

    let config = Arc::new(AppConfig::from_env().map_err(anyhow::Error::msg)?);
    let addr   = format!("{}:{}", config.host, config.port);

    // Database setup
    tracing::info!("Connecting to database…");
    let db = Database::connect(&config.database_url).await?;

    // Run pending migrations automatically on startup
    use migration::{Migrator, MigratorTrait};
    Migrator::up(&db, None).await?;
    tracing::info!("Migrations applied");

    // ── Repositories (infrastructure)
    let user_repo:    Arc<_> = Arc::new(UserRepositoryImpl::new(db.clone()));
    let vendor_repo:  Arc<_> = Arc::new(VendorRepositoryImpl::new(db.clone()));
    let product_repo: Arc<_> = Arc::new(ProductRepositoryImpl::new(db.clone()));
    let order_repo:   Arc<_> = Arc::new(OrderRepositoryImpl::new(db.clone()));
    let payment_repo: Arc<_> = Arc::new(PaymentRepositoryImpl::new(db.clone()));

    // Payment gateway (infrastructure)
    let stripe: Arc<_> = Arc::new(StripeGateway::new(
        config.stripe_secret_key.clone(),
        config.stripe_webhook_secret.clone(),
    ));

    // Use cases
    let users    = Arc::new(UserUseCases::new(user_repo.clone(), config.clone()));
    let vendors  = Arc::new(VendorUseCases::new(vendor_repo.clone(), user_repo.clone()));
    let products = Arc::new(ProductUseCases::new(product_repo.clone(), vendor_repo.clone()));
    let orders   = Arc::new(OrderUseCases::new(order_repo.clone(), product_repo.clone()));
    let payments = Arc::new(PaymentUseCases::new(payment_repo, order_repo, stripe));

    // Shared state
    let state = web::Data::new(AppState { users, vendors, products, orders, payments });

    // Config is also needed by the auth extractor
    let config_data = web::Data::new(config.clone());

    let cors_origin = config.cors_origin.clone();

    // HTTP server
    tracing::info!("Listening on http://{addr}");

    HttpServer::new(move || {
        let cors = if cors_origin == "*" {
            Cors::permissive()
        } else {
            Cors::default()
                .allowed_origin(&cors_origin)
                .allow_any_method()
                .allow_any_header()
                .max_age(3600)
        };

        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(state.clone())
            .app_data(config_data.clone())
            // Reject oversized JSON bodies (1 MB)
            .app_data(web::JsonConfig::default().limit(1_048_576))
            .configure(routes::configure)
    })
    .bind(&addr)?
    .run()
    .await?;

    Ok(())
}
