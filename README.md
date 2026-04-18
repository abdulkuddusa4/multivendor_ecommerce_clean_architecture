# Multivendor E-Commerce Backend

A production-ready multivendor e-commerce REST API built in Rust following **Clean Architecture** principles.

| Layer | Technology |
|-------|-----------|
| HTTP / Adapters | `actix-web 4` + `actix-cors` |
| Database / ORM  | `sea-orm 0.12` (entity-first, PostgreSQL) |
| Payments        | Stripe PaymentIntents API (raw HTTP via `reqwest`) |
| Auth            | JWT (HS256) via `jsonwebtoken` |

---

## Architecture

```
src/
├── domain/          ← Pure Rust. Zero framework deps. Source of truth.
│   ├── entities/    User · Vendor · Product · Order · OrderItem · Payment
│   ├── repositories/  Async repository traits (interfaces)
│   └── errors.rs    DomainError
│
├── application/     ← Business logic. Depends only on domain.
│   ├── use_cases/   RegisterUser · Login · CreateVendor · CreateOrder · InitiatePayment …
│   ├── dtos/        Validated request/response shapes
│   ├── ports/       PaymentGateway trait
│   └── services/    TokenService (JWT)
│
├── adapters/        ← HTTP boundary. Translates HTTP ↔ use-cases.
│   └── http/
│       ├── handlers/   One file per aggregate
│       ├── middleware/  AuthenticatedUser extractor (JWT)
│       └── routes.rs   All /api/v1/* routes
│
└── infrastructure/  ← I/O. Depends on everything above.
    ├── database/
    │   ├── models/      sea-orm entity-first models (source of truth for schema)
    │   └── repositories/ Trait implementations
    └── payment/
        └── stripe_gateway.rs  Stripe API client + HMAC webhook verifier
```

**Dependency rule**: arrows point inward only.
`infrastructure → adapters → application → domain`

---

## Entity-First Approach

Entities in `src/infrastructure/database/models/` are written **by hand first**. They use sea-orm's `DeriveEntityModel` macro and fully declare relations with `DeriveRelation`. Migrations in `migration/src/` are then written to match those entities exactly — no code generation from the CLI is ever used. The `Migrator` runs automatically on server startup.

```
Entity (written first)  →  Migration (matches entity)  →  PostgreSQL table
```

---

## Quick Start

### Prerequisites
- Rust ≥ 1.85
- PostgreSQL ≥ 14
- A [Stripe](https://stripe.com) test account

### Local setup

```bash
# 1. Clone and enter
git clone <repo> && cd multivendor-ecommerce

# 2. Create the database
createdb multivendor_ecommerce

# 3. Configure environment
cp .env.example .env
# Edit .env and fill in:
#   DATABASE_URL, JWT_SECRET, STRIPE_SECRET_KEY, STRIPE_WEBHOOK_SECRET

# 4. Run migrations
cargo run -p migration -- up

# 5. Start the server (auto-migrates on startup too)
cargo run --bin server
```

### Docker Compose

```bash
# Add Stripe keys to .env first, then:
docker compose up --build
# API available at http://localhost:8080
```

### Stripe webhook (local)

```bash
stripe listen --forward-to localhost:8080/api/v1/webhooks/stripe
# Copy the webhook signing secret into STRIPE_WEBHOOK_SECRET in .env
```

---

## API Reference

### Authentication
All protected endpoints require:
```
Authorization: Bearer <access_token>
```

### Endpoints

#### Auth
| Method | Path | Body | Auth |
|--------|------|------|------|
| `POST` | `/api/v1/auth/register` | `{email, password, full_name}` | — |
| `POST` | `/api/v1/auth/login` | `{email, password}` | — |

#### Users
| Method | Path | Auth |
|--------|------|------|
| `GET`   | `/api/v1/users/me` | JWT |
| `PATCH` | `/api/v1/users/me` | JWT |

#### Vendors
| Method | Path | Auth |
|--------|------|------|
| `GET`   | `/api/v1/vendors` | — |
| `POST`  | `/api/v1/vendors` | JWT |
| `GET`   | `/api/v1/vendors/:id` | — |
| `PATCH` | `/api/v1/vendors/:id` | JWT (owner) |
| `POST`  | `/api/v1/vendors/:id/approve` | JWT (admin) |
| `POST`  | `/api/v1/vendors/:id/suspend` | JWT (admin) |

#### Products
| Method | Path | Auth |
|--------|------|------|
| `GET`    | `/api/v1/products` | — |
| `GET`    | `/api/v1/products/:id` | — |
| `GET`    | `/api/v1/vendors/:vendor_id/products` | — |
| `POST`   | `/api/v1/vendors/:vendor_id/products` | JWT (vendor owner) |
| `PATCH`  | `/api/v1/products/:id` | JWT (vendor owner) |
| `DELETE` | `/api/v1/products/:id` | JWT (vendor owner) |

#### Orders
| Method | Path | Auth |
|--------|------|------|
| `POST` | `/api/v1/orders` | JWT |
| `GET`  | `/api/v1/orders` | JWT (own orders) |
| `GET`  | `/api/v1/orders/:id` | JWT |
| `POST` | `/api/v1/orders/:id/cancel` | JWT |
| `POST` | `/api/v1/orders/:id/fulfil` | JWT (admin/vendor) |

#### Payments
| Method | Path | Notes | Auth |
|--------|------|-------|------|
| `POST` | `/api/v1/orders/:id/pay` | Creates PaymentIntent, returns `client_secret` | JWT |
| `GET`  | `/api/v1/orders/:id/payment` | Payment status | JWT |
| `POST` | `/api/v1/webhooks/stripe` | Stripe webhook (HMAC verified) | Stripe-Signature |

#### Health
| Method | Path |
|--------|------|
| `GET` | `/health` |

---

## Payment Flow

```
Customer                   API Server                        Stripe
   │                           │                               │
   │  POST /orders             │                               │
   │──────────────────────────►│  creates Order (Pending)      │
   │◄──────────────────────────│                               │
   │                           │                               │
   │  POST /orders/:id/pay     │                               │
   │──────────────────────────►│  POST /v1/payment_intents     │
   │                           │──────────────────────────────►│
   │                           │◄──────────────────────────────│
   │  { client_secret }        │  Order → PaymentProcessing    │
   │◄──────────────────────────│                               │
   │                           │                               │
   │  stripe.confirmPayment()  │                               │
   │  (Stripe.js on frontend)  │                               │
   │──────────────────────────────────────────────────────────►│
   │                           │                               │
   │                           │  POST /webhooks/stripe        │
   │                           │◄──────────────────────────────│
   │                           │  verify HMAC-SHA256           │
   │                           │  payment_intent.succeeded     │
   │                           │  Order → Paid                 │
   │                           │  Payment → Succeeded          │
```

---

## Database Schema

```sql
users          id · email · password_hash · full_name · role · is_active
vendors        id · owner_id → users · name · description · status
products       id · vendor_id → vendors · name · description · price · stock · status
orders         id · customer_id → users · status · total_amount · stripe_payment_intent_id · shipping_address
order_items    id · order_id → orders · product_id → products · vendor_id · quantity · unit_price
payments       id · order_id → orders · stripe_payment_intent_id · client_secret · amount · currency · status
```

**Status enums** (stored as strings):

| Entity | Values |
|--------|--------|
| `UserRole` | `customer` · `vendor_owner` · `admin` |
| `VendorStatus` | `pending` · `active` · `suspended` |
| `ProductStatus` | `active` · `inactive` · `out_of_stock` |
| `OrderStatus` | `pending` · `payment_processing` · `paid` · `fulfilled` · `cancelled` · `refunded` |
| `PaymentStatus` | `pending` · `processing` · `succeeded` · `failed` · `cancelled` · `refunded` |

---

## Migration Commands

```bash
# Apply all pending migrations
cargo run -p migration -- up

# Roll back the last migration
cargo run -p migration -- down

# Check migration status
cargo run -p migration -- status

# Generate a new migration file
cargo run -p migration -- generate <migration_name>
```

---

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | ✅ | — | `postgres://user:pass@host:5432/db` |
| `JWT_SECRET` | ✅ | — | Signing key (use a long random string) |
| `STRIPE_SECRET_KEY` | ✅ | — | `sk_test_…` or `sk_live_…` |
| `STRIPE_WEBHOOK_SECRET` | ✅ | — | `whsec_…` from Stripe dashboard |
| `HOST` | — | `127.0.0.1` | Bind address |
| `PORT` | — | `8080` | Bind port |
| `JWT_EXPIRY_HOURS` | — | `24` | Token lifetime |
| `CORS_ORIGIN` | — | `*` | Allowed CORS origin |
| `RUST_LOG` | — | — | e.g. `multivendor_ecommerce=debug` |

---

## Adding a New Feature (Clean Architecture Workflow)

1. **Domain** — add entity fields or a new entity in `src/domain/entities/`
2. **Repository trait** — add method to `src/domain/repositories/mod.rs`
3. **Migration** — add a new migration file in `migration/src/` that matches
4. **sea-orm model** — add/update the model in `src/infrastructure/database/models/`
5. **Repository impl** — implement the new method in `src/infrastructure/database/repositories/`
6. **DTO** — add request/response shape in `src/application/dtos/mod.rs`
7. **Use case** — add business logic in `src/application/use_cases/`
8. **Handler** — add HTTP handler in `src/adapters/http/handlers/`
9. **Route** — register it in `src/adapters/http/routes.rs`
