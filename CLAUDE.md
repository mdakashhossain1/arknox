# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**Arknox** is a freelance project management platform built on **CodeIgniter 3** (PHP). It serves three user types: public visitors, registered clients (users), and administrators. The live domain is `arknox.in`.

Local development URL: `http://localhost/arknox/`

## Environment Setup

- Runs on **XAMPP 8.1** with Apache + MySQL
- Copy `.env.example` to `.env` and fill in credentials (DB, API keys, etc.)
- Base URL is read from `$_ENV['BASE_URL']` in `application/config/config.php`
- Run `composer install` after cloning to install PHP dependencies (`pragmarx/google2fa`, `tecnickcom/tcpdf`, `intervention/image`, `vlucas/phpdotenv`)
- Database: import `datbase/u180592607_arknox_offecal.sql`, then apply SQL files in `migration_database/` in order

## Database Migrations

CodeIgniter migrations are in `application/migrations/`. Ad-hoc SQL patches are in `migration_database/`. Run patches manually via phpMyAdmin or MySQL CLI — there is no automated migration runner for the SQL patch files.

## Architecture

### Framework
CodeIgniter 3 MVC with `$config['index_page'] = ''` (mod_rewrite enabled, no `index.php` in URLs).

### Auto-loaded components (`application/config/autoload.php`)
- **Libraries**: `database`, `email`, `session`
- **Helpers**: `url`, `mail`

### Controller Groups
- **Public**: `Home`, `Blog`, `Store`, `Search`, `Contact`, `Auth`, `Login`, `GoogleLogin`, `ForgotPassword`
- **User panel**: `Users`, `Dashboard` — all methods must call `$this->_render()` (see below)
- **Admin panel**: `Admin`, `Dashboard` (admin_dashboard route), plus subdirectory `application/controllers/admin/` for blog/store admin CRUD
- **Payments**: `PaymentController` (Razorpay + Cashfree), `StorePayment`
- **Utilities**: `Cron`, `CronTest`, `ImageController`, `Migrate`, `MigrateController`

### Master Layout System (user panel)

All user-panel views use a master layout pattern — **do not use raw `$this->load->view()` in Users/Dashboard controllers**. Use `$this->_render($view, $data)` instead.

How it works:
1. `_render()` calls `clear_sections()`, loads the view capturing its output, retrieves CSS/JS sections, then loads `application/views/users/master_layout.php`.
2. View files contain only page content. Wrap page-specific CSS in `<?php start_css(); ?> ... <?php end_css(); ?>` and JS in `<?php start_js(); ?> ... <?php end_js(); ?>`.
3. `base_url` JavaScript variable is automatically injected — use `base_url + 'users/save'` in AJAX calls, not PHP echoes inside `<script>`.
4. The layout helper (`application/helpers/layout_helper.php`) must be loaded in the controller constructor: `$this->load->helper('layout');`.

Shared JS utilities available from `assets/js/user-panel.js`: `showSuccess()`, `showError()`, `showConfirm()`, `initDataTable()`.

### Admin panel views
Admin views are in `application/views/admin/`. They use a different layout approach — check existing admin controllers for the pattern before adding new admin pages.

### Helpers
Custom helpers in `application/helpers/`:
- `layout_helper.php` — master layout sections (`start_css`, `end_css`, `start_js`, `end_js`, `get_css`, `get_js`, `clear_sections`, `base_url_script`)
- `env_helper.php` — `env($key, $default)` and `load_env()` backed by `vlucas/phpdotenv`
- `mail_helper.php` — email sending wrappers
- `pdf_helper.php` — PDF generation via TCPDF
- `sms_helper.php` — SMS via `application/libraries/Sms_lib.php`
- `jwt_helper.php`, `hmac_helper.php` — token utilities
- `social_media_helper.php`

### Libraries (`application/libraries/`)
- `Face_validation_service.php` — KYC face check
- `Google2fa_lib.php` — 2FA using `pragmarx/google2fa`
- `Sitemap_manager.php`
- `Sms_lib.php`
- `Turnstile_lib.php` — Cloudflare Turnstile CAPTCHA

### Key Models
- `User_model.php` — user accounts, KYC, profile lock (`profile_locked` field)
- `ProjectOrderModel.php` — project orders, payment periods, active/complete/hold status
- `PaymentModel.php` — payment records
- `Admin_model.php` — admin operations
- `Settings_model.php` — site-wide settings stored in DB
- `Blog_model.php`, `Store_model.php` — blog posts/categories/tags and digital product store

### Profile Lock
Users are locked from editing personal info once KYC is uploaded (`profile_locked = 1` in `users` table). Admin can manually lock/unlock via SQL. See `PROFILE_LOCK_SETUP.md` for details.

### Payment Gateways
- **Razorpay** (online) — `PaymentController::create_order` / `verify_payment`
- **Cashfree** — `PaymentController::create_cashfree_order` / `cashfree_callback` / `cashfree_webhook`
- **Offline payments** — bank transfer proof upload, admin approval workflow

### Third-party packages (`application/third_party/vendor/`)
- `firebase/php-jwt` — JWT tokens
- `google/apiclient` — Google OAuth (used by `GoogleLogin`)
- `razorpay/razorpay` — Razorpay SDK
- `guzzlehttp/guzzle` — HTTP client

## Adding a New User-Panel Page

1. Create `application/views/users/my_page.php` — content only, use `start_css`/`end_css`/`start_js`/`end_js`
2. Add a method to `application/controllers/Users.php` calling `$this->_render('users/my_page', $data)`
3. Add a route in `application/config/routes.php` if the default CI URL pattern isn't suitable
4. Optionally add a sidebar link in `application/views/users/master_layout.php`
