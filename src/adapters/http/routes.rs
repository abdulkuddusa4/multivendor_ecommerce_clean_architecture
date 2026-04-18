use actix_web::web;

use super::handlers::{
    health_handler, order_handler, payment_handler,
    product_handler, user_handler, vendor_handler,
};

pub fn configure(cfg: &mut web::ServiceConfig) {
    // ── Health ─────────────────────────────────────────────────────────────
    cfg.route("/health", web::get().to(health_handler::health));

    cfg.service(
        web::scope("/api/v1")
            // ── Auth ──────────────────────────────────────────────────────
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(user_handler::register))
                    .route("/login",    web::post().to(user_handler::login)),
            )
            // ── Users ─────────────────────────────────────────────────────
            .service(
                web::scope("/users")
                    .route("/me", web::get().to(user_handler::get_profile))
                    .route("/me", web::patch().to(user_handler::update_profile)),
            )
            // ── Vendors ───────────────────────────────────────────────────
            .service(
                web::scope("/vendors")
                    .route("",                       web::get().to(vendor_handler::list_vendors))
                    .route("",                       web::post().to(vendor_handler::create_vendor))
                    .route("/{id}",                  web::get().to(vendor_handler::get_vendor))
                    .route("/{id}",                  web::patch().to(vendor_handler::update_vendor))
                    .route("/{id}/approve",          web::post().to(vendor_handler::approve_vendor))
                    .route("/{id}/suspend",          web::post().to(vendor_handler::suspend_vendor))
                    .route("/{vendor_id}/products",  web::get().to(product_handler::list_vendor_products))
                    .route("/{vendor_id}/products",  web::post().to(product_handler::create_product)),
            )
            // ── Products ──────────────────────────────────────────────────
            .service(
                web::scope("/products")
                    .route("",      web::get().to(product_handler::list_products))
                    .route("/{id}", web::get().to(product_handler::get_product))
                    .route("/{id}", web::patch().to(product_handler::update_product))
                    .route("/{id}", web::delete().to(product_handler::delete_product)),
            )
            // ── Orders ────────────────────────────────────────────────────
            .service(
                web::scope("/orders")
                    .route("",             web::post().to(order_handler::create_order))
                    .route("",             web::get().to(order_handler::list_my_orders))
                    .route("/{id}",        web::get().to(order_handler::get_order))
                    .route("/{id}/cancel", web::post().to(order_handler::cancel_order))
                    .route("/{id}/fulfil", web::post().to(order_handler::fulfil_order))
                    // Payment sub-resources on orders
                    .route("/{id}/pay",     web::post().to(payment_handler::initiate_payment))
                    .route("/{id}/payment", web::get().to(payment_handler::get_order_payment)),
            )
            // ── Webhooks ──────────────────────────────────────────────────
            .service(
                web::scope("/webhooks")
                    .route("/stripe", web::post().to(payment_handler::stripe_webhook)),
            ),
    );
}
