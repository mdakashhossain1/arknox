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

### Frontend Design Stack

#### Admin Panel — Tailwind CSS + daisyUI
The admin panel master layout uses **Tailwind CSS** (utility-first) + **daisyUI** (component library) loaded via CDN. **Do not write custom CSS blocks for the admin layout — use Tailwind utilities and daisyUI component classes exclusively.**

- **daisyUI CDN**: `https://cdn.jsdelivr.net/npm/daisyui@4.12.10/dist/full.min.css`
- **Tailwind Play CDN**: `https://cdn.tailwindcss.com` (configured with `preflight: false` to avoid conflicts with Bootstrap 4 classes used in existing content views)
- **Bootstrap 4** (local `assets/css/bootstrap.min.css`) is loaded *after* Tailwind/daisyUI and handles component styling in existing content views (`card`, `table`, `btn`, etc.)

**Layout structure** (daisyUI drawer pattern):
```html
<div class="drawer lg:drawer-open">
  <input id="admin-drawer" type="checkbox" class="drawer-toggle" />
  <div class="drawer-content">  <!-- topnav + main + footer here --></div>
  <div class="drawer-side">    <!-- sidebar menu here --></div>
</div>
```

**Key daisyUI components used:**
- `drawer`, `drawer-open`, `drawer-content`, `drawer-side`, `drawer-overlay` — responsive sidebar layout
- `navbar`, `navbar-start`, `navbar-end` — top navigation bar
- `menu`, `menu-title` + `<details>/<summary>` — sidebar navigation with collapsible submenus
- `dropdown`, `dropdown-end`, `dropdown-content` — topnav dropdowns (notifications, messages, user)
- `indicator`, `indicator-item`, `badge` — unread count badges on icons
- `btn`, `btn-ghost`, `btn-circle` — icon buttons in topnav

**Theme:** Dark mode has been removed from both admin and user panels. Do not add dark mode toggles, `localStorage` theme persistence, or `body.dark-mode` CSS blocks.

**Brand colour (orange #F25C05):** Applied via Tailwind utilities (`bg-orange-600`, `text-orange-600`, `border-orange-500`, `from-orange-500 to-orange-700`, etc.). Do not override daisyUI CSS variables for this.

**When adding a new admin page:**
1. Do not add `<style>` blocks for layout — use Tailwind utilities inline
2. For page-specific overrides use `start_css()`/`end_css()` only if Tailwind utilities are insufficient
3. The sidebar navigation is in `application/views/admin/sidebar.php` — add new links there

### JavaScript Architecture — Admin Panel

The admin panel uses **htmx + Alpine.js**. **Never write per-page `.js` files, standalone JS functions, or inline `fetch()`/jQuery AJAX for page interactions.** All behaviour must come from htmx attributes or Alpine.js directives.

#### htmx — all HTTP requests
htmx handles every GET/POST/delete via HTML attributes. No `fetch()` or `$.ajax()`:
- `hx-get`, `hx-post` — trigger requests on click/submit
- `hx-target`, `hx-swap` — where to inject the response
- `hx-confirm="..."` — confirmation dialog (global handler in `master_layout.php` converts to SweetAlert2 automatically)
- `hx-indicator="#el-id"` — show a loading spinner during the request
- `hx-trigger="load"` — fire the request immediately on page load (used to load form partials into containers)
- `hx-encoding="multipart/form-data"` — required for file upload forms

#### Alpine.js — all UI state
Alpine.js handles client-side state only. Never write `onclick="..."`, standalone JS functions (`openModal()`, `closeModal()`), or jQuery for UI toggling:
- `x-data="{ open: false }"` — simple boolean state on a wrapper element
- `x-show="open"` / `@click="open = true"` — show/hide modals, panels
- `x-model` — two-way binding for dynamic form fields
- `x-for`, `x-if` — loops and conditionals in templates
- Do not put API calls, `fetch()`, or complex logic inside `x-data`

#### Partials pattern — forms and modals
All form content and modal bodies go in `application/views/admin/partials/`. Rules:
- **Partials are pure PHP/HTML — zero JavaScript inside**
- Use htmx attributes (`hx-post`, `hx-target`, `hx-swap`, `hx-indicator`) directly on form elements
- The controller serves a partial via a dedicated method: `$this->load->view('admin/partials/foo', $data)`
- For htmx-loaded-on-demand (edit modals): controller method responds to `HTTP_HX_REQUEST`, loads the partial
- For always-visible sections (upload forms, add forms): use `hx-trigger="load"` on the container in the main view

#### Controller responses for htmx requests
```php
// Detect htmx
if ($this->input->server('HTTP_HX_REQUEST')) {
    // Success → redirect
    header('HX-Redirect: ' . base_url('admin/my_page')); exit;
    // Error → return HTML fragment (htmx swaps into hx-target)
    echo '<div class="alert alert-error">...</div>'; return;
    // Delete row → empty 200 (htmx removes hx-target="closest tr")
    $this->output->set_status_header(200); exit;
}
```

#### The only JS allowed in a view
```php
<?php start_js(); ?>
<script>
$(document).ready(function () {
    $('#dataTable').DataTable({ order: [[0, 'desc']], pageLength: 25 });
});
</script>
<?php end_js(); ?>
```
DataTable initialisation is the **only** JavaScript that may appear in a view file. Everything else is htmx attributes or Alpine.js directives.

**Do not create separate `.js` files per admin page.** The global setup in `master_layout.php` covers htmx CDN, Alpine.js CDN, and the `htmx:confirm` → SweetAlert2 bridge.

### Adding a New Admin Page

1. **View** — create `application/views/admin/my_page.php`:
   - Page header (`<h1>`, description) using Tailwind utilities
   - Card containers: `bg-base-100 rounded-xl border border-base-300 shadow-sm`
   - For add forms: use `hx-trigger="load"` container that loads `partials/my_add_form.php`
   - For edit modals: modal overlay with Alpine.js `x-data="{ open: false }"`, body loaded via htmx on button click
   - Table: daisyUI `table` class + `border-collapse` Tailwind utilities
   - Delete buttons: `hx-post`, `hx-confirm`, `hx-target="closest tr"`, `hx-swap="outerHTML"`
   - `start_js()` block: DataTable init only

2. **Partials** — create `application/views/admin/partials/my_form.php`:
   - Pure PHP/HTML — no `<script>` tags
   - Form uses `hx-post`, `hx-encoding` (if file upload), `hx-target`, `hx-indicator`
   - Pre-fill fields from `$data` passed by the controller

3. **Controller** — add methods to `Admin.php` (or relevant controller):
   - Page method: load model data, call `$this->_render_admin('admin/my_page', $data)`
   - Partial method: load record, `$this->load->view('admin/partials/my_form', $data)`
   - Save/update method: detect `HTTP_HX_REQUEST`, return `HX-Redirect` or error HTML
   - Delete method: detect `HTTP_HX_REQUEST`, return empty 200

4. **Sidebar** — add link in `application/views/admin/sidebar.php` under the correct section

5. **Design rules** — always follow:
   - Tailwind CSS utilities for all spacing, colour, layout — no `<style>` blocks
   - daisyUI components (`btn`, `badge`, `input`, `select`, `modal`, `alert`, etc.)
   - Brand orange: `bg-orange-600`, `text-orange-600`, `border-orange-500`
   - Never use Bootstrap 4 classes (`card`, `card-body`, `btn-primary`, etc.) in new pages

#### User Panel — Bootstrap 5 + custom CSS
The user panel (`application/views/users/master_layout.php`) uses Bootstrap 5 CDN + custom `<style>` block with CSS variables for light/dark mode. This is a separate, independent design from the admin panel.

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
