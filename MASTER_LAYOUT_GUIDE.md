# Master Layout System - Complete Guide

## Table of Contents
1. [Overview](#overview)
2. [How It Works](#how-it-works)
3. [Architecture](#architecture)
4. [Implementation](#implementation)
5. [File Structure](#file-structure)
6. [Step-by-Step Flow](#step-by-step-flow)
7. [Usage Examples](#usage-examples)
8. [Adding New Pages](#adding-new-pages)
9. [Troubleshooting](#troubleshooting)

---

## Overview

The Master Layout System is a template pattern implementation for CodeIgniter 3 that eliminates code duplication across view files.

### Problem Solved
**Before**: Each of 14 view files contained:
- Full HTML structure (DOCTYPE, html, head, body)
- Sidebar include
- Topnav include
- Footer include
- 50+ lines of CSS/JS library includes
- **Total**: 300-400 lines per file

**After**: Each view file contains:
- Only page-specific content
- Page-specific CSS (wrapped in start_css/end_css)
- Page-specific JavaScript (wrapped in start_js/end_js)
- **Total**: 60-180 lines per file (40-60% reduction)

### Benefits
- **Code Reduction**: 40-60% smaller view files
- **Single Source**: Update sidebar once, affects all pages
- **CDN Performance**: All libraries from CDN (faster, cached)
- **Maintainability**: Clean separation of concerns
- **Consistency**: All pages use same Bootstrap 5 styling

---

## How It Works

### Visual Flow

```
User Request
    ↓
Controller Method (e.g., completed_payment())
    ↓
Calls _render('users/completed_payment', $data)
    ↓
_render() Method
    ├── Clears previous sections
    ├── Loads view file (captures output)
    │   ├── start_css() → captures CSS → end_css()
    │   ├── HTML content output
    │   └── start_js() → captures JavaScript → end_js()
    ├── Retrieves captured CSS/JS from layout helper
    └── Loads master_layout.php with:
        ├── $content (HTML)
        ├── $additional_css (page CSS)
        └── $additional_js (page JavaScript + base_url)
            ↓
Master Layout Assembles Final HTML
    ├── <head>
    │   ├── Bootstrap CDN
    │   ├── Master CSS (sidebar/topnav styles)
    │   └── $additional_css injected here
    ├── <body>
    │   ├── Sidebar (integrated)
    │   ├── Top Navigation (integrated)
    │   ├── Content Area
    │   │   └── $content injected here
    │   ├── Footer
    │   ├── Core JS Libraries (jQuery, Bootstrap, etc.)
    │   └── $additional_js injected here
    └── </body>
        ↓
Complete HTML Sent to Browser
```

---

## Architecture

### Core Components

```
┌─────────────────────────────────────────────────────┐
│               MASTER LAYOUT SYSTEM                  │
├─────────────────────────────────────────────────────┤
│                                                     │
│  ┌──────────────────────────────────────────────┐  │
│  │  master_layout.php                           │  │
│  │  - Full HTML structure                       │  │
│  │  - Sidebar (integrated)                      │  │
│  │  - Top Navigation (integrated)               │  │
│  │  - Footer                                    │  │
│  │  - CDN library includes                      │  │
│  │  - Content injection points                  │  │
│  └──────────────────────────────────────────────┘  │
│                      ↑                              │
│                      │ Uses                         │
│  ┌──────────────────────────────────────────────┐  │
│  │  layout_helper.php                           │  │
│  │  - start_css() / end_css()                   │  │
│  │  - start_js() / end_js()                     │  │
│  │  - get_css() / get_js()                      │  │
│  │  - base_url_script()                         │  │
│  │  - clear_sections()                          │  │
│  └──────────────────────────────────────────────┘  │
│                      ↑                              │
│                      │ Uses                         │
│  ┌──────────────────────────────────────────────┐  │
│  │  Controller _render() Method                 │  │
│  │  - Prepares data                             │  │
│  │  - Loads view (captures output)              │  │
│  │  - Retrieves CSS/JS sections                 │  │
│  │  - Passes to master layout                   │  │
│  └──────────────────────────────────────────────┘  │
│                      ↑                              │
│                      │ Called by                    │
│  ┌──────────────────────────────────────────────┐  │
│  │  View Files (Content Only)                   │  │
│  │  - dashboard.php                             │  │
│  │  - pending_payment.php                       │  │
│  │  - completed_payment.php                     │  │
│  │  - active_projects.php                       │  │
│  │  - etc.                                      │  │
│  └──────────────────────────────────────────────┘  │
│                                                     │
└─────────────────────────────────────────────────────┘
```

---

## Implementation

### 1. Master Layout File

**File**: `application/views/users/master_layout.php`

**Purpose**: Single template containing all structure

**Key Sections**:
```php
<!DOCTYPE html>
<html>
<head>
    <title><?php echo $title; ?></title>

    <!-- Bootstrap 5 CDN -->
    <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.1.3/...">

    <!-- Master CSS (sidebar, topnav) -->
    <style>
        .sidebar-bootstrap { ... }
        .topbar { ... }
    </style>

    <!-- PAGE-SPECIFIC CSS INJECTION -->
    <?php echo $additional_css; ?>
</head>
<body>
    <!-- Sidebar -->
    <div class="sidebar-bootstrap">
        <ul class="sidebar-nav">
            <li><a href="<?php echo base_url('users/dashboard'); ?>">Dashboard</a></li>
            <!-- More menu items -->
        </ul>
    </div>

    <!-- Top Navigation -->
    <nav class="topbar">
        <!-- Search, messages, user dropdown -->
    </nav>

    <!-- Main Content -->
    <div class="container-fluid">
        <!-- PAGE CONTENT INJECTION -->
        <?php echo $content; ?>
    </div>

    <!-- Footer -->
    <footer>...</footer>

    <!-- Core JS Libraries -->
    <script src="https://code.jquery.com/jquery-3.6.0.min.js"></script>
    <script src="user-panel.js"></script>

    <!-- PAGE-SPECIFIC JS INJECTION -->
    <?php echo $additional_js; ?>
</body>
</html>
```

---

### 2. Layout Helper

**File**: `application/helpers/layout_helper.php`

**Purpose**: Content section management using output buffering

**Key Functions**:

```php
// Clear all stored sections
function clear_sections() {
    $GLOBALS['layout_sections'] = [
        'additional_css' => '',
        'additional_js' => ''
    ];
}

// CSS Section Management
function start_css() {
    ob_start();  // Start output buffering
}

function end_css() {
    $css_content = ob_get_clean();  // Get buffer & clear
    $GLOBALS['layout_sections']['additional_css'] .= $css_content;
}

function get_css() {
    return $GLOBALS['layout_sections']['additional_css'] ?? '';
}

// JavaScript Section Management
function start_js() {
    ob_start();  // Start output buffering
}

function end_js() {
    $js_content = ob_get_clean();  // Get buffer & clear
    $GLOBALS['layout_sections']['additional_js'] .= $js_content;
}

function get_js() {
    return $GLOBALS['layout_sections']['additional_js'] ?? '';
}

// Inject base_url variable for JavaScript
function base_url_script() {
    return '<script>var base_url = "' . base_url() . '";</script>' . "\n";
}
```

**How Output Buffering Works**:
1. `ob_start()` - Tells PHP to capture output instead of displaying
2. Content between start/end is captured in buffer
3. `ob_get_clean()` - Retrieves buffer content and clears it
4. Stored in `$GLOBALS` array for later retrieval

---

### 3. Controller _render() Method

**File**: `application/controllers/Users.php` (also in Dashboard.php)

**Purpose**: Central method to load views with master layout

```php
private function _render($view, $data = array())
{
    // 1. Get user data if not provided
    if (!isset($data['user_data'])) {
        $email = $this->session->userdata('email');
        if ($email) {
            $data['user_data'] = $this->User_model->getUserByEmail($email);
        }
    }

    // 2. Set default title
    if (!isset($data['title'])) {
        $data['title'] = 'User Panel | ARknox';
    }

    // 3. Clear previous sections
    clear_sections();

    // 4. Load view and CAPTURE output (true = return as string)
    $content = $this->load->view($view, $data, true);

    // 5. Prepare layout data
    $layout_data = array_merge($data, array(
        'content' => get_content() ?: $content,
        'additional_css' => get_css(),
        'additional_js' => get_js() . base_url_script()
    ));

    // 6. Load master layout
    $this->load->view('users/master_layout', $layout_data);
}
```

**Key Points**:
- Third parameter `true` in `load->view()` returns output as string instead of displaying
- `clear_sections()` prevents CSS/JS from previous page loads
- `base_url_script()` injects JavaScript variable for AJAX calls

---

### 4. View File Structure

**File**: `application/views/users/completed_payment.php`

**Purpose**: Contains only page-specific content

```php
<?php start_css(); ?>
<style>
/* Page-specific CSS only */
.status-completed {
    background-color: #28a745;
    color: #fff;
    padding: 5px 10px;
    border-radius: 12px;
}
</style>
<?php end_css(); ?>

<!-- PAGE CONTENT ONLY - No HTML/HEAD/BODY tags -->
<h1 class="h3 mb-2 text-gray-800">Completed Payments</h1>
<p class="mb-4">List of your completed payments for all projects.</p>

<!-- Stats Cards -->
<div class="row mb-4">
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-warning shadow h-100 py-2">
            <div class="card-body">
                <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                    Pending Payments
                </div>
                <div class="h5 mb-0 font-weight-bold text-gray-800">
                    <?php echo $total_pending_payments; ?>
                </div>
            </div>
        </div>
    </div>
    <!-- More cards -->
</div>

<!-- DataTable -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Completed Payments</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="projectsTable" class="table table-bordered">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Project Name</th>
                        <th>Amount</th>
                        <th>Status</th>
                    </tr>
                </thead>
                <tbody>
                    <?php foreach ($payments as $payment): ?>
                        <tr>
                            <td><?php echo $payment['id']; ?></td>
                            <td><?php echo $payment['project_name']; ?></td>
                            <td>₹<?php echo number_format($payment['amount'], 2); ?></td>
                            <td>
                                <span class="status-completed">
                                    <i class="fas fa-check-circle"></i> Completed
                                </span>
                            </td>
                        </tr>
                    <?php endforeach; ?>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    // Initialize DataTable
    $('#projectsTable').DataTable();

    // Format dates with Moment.js
    $('.payment-date').each(function() {
        var date = $(this).text().trim();
        if (date) {
            var formattedDate = moment(date).format('DD MMM YYYY');
            $(this).text(formattedDate);
        }
    });
});
</script>
<?php end_js(); ?>
```

---

## File Structure

```
application/
├── controllers/
│   ├── Users.php (has _render() method)
│   └── Dashboard.php (has _render() method)
│
├── helpers/
│   └── layout_helper.php (NEW - content section management)
│
├── models/
│   ├── User_model.php
│   └── ProjectOrderModel.php
│
└── views/
    └── users/
        ├── master_layout.php (NEW - master template)
        │
        ├── dashboard.php (REFACTORED - content only)
        ├── sendmessage.php (REFACTORED)
        ├── adminmessage.php (REFACTORED)
        ├── active_projects.php (REFACTORED)
        ├── complete_projects.php (REFACTORED)
        ├── hold_projects.php (REFACTORED)
        ├── pending_payment.php (REFACTORED)
        └── completed_payment.php (REFACTORED)

assets/
└── js/
    └── user-panel.js (NEW - shared JavaScript utilities)
```

---

## Step-by-Step Flow

### Example: User visits Completed Payments page

```
1. Browser Request
   http://localhost/arknox/users/completed_payment

2. CodeIgniter Routing
   Routes to: Users::completed_payment()

3. Controller Method Executes
   File: application/controllers/Users.php

   public function completed_payment()
   {
       $data['title'] = 'Arknox | Completed Payments';
       $user_id = $this->session->userdata('user_id');
       $data['payments'] = $this->ProjectOrderModel->get_completed_payments_by_user($user_id);
       $data['total_pending_payments'] = ...;

       $this->_render('users/completed_payment', $data);  // KEY!
   }

4. _render() Method Takes Over
   - Clears previous sections: clear_sections()
   - Loads view file: $content = $this->load->view('users/completed_payment', $data, true);

5. View File Executes (completed_payment.php)
   - start_css() → captures CSS → end_css()
   - Outputs HTML content (captured in $content variable)
   - start_js() → captures JavaScript → end_js()

6. Layout Helper Stores Sections
   - CSS stored in: $GLOBALS['layout_sections']['additional_css']
   - JS stored in: $GLOBALS['layout_sections']['additional_js']

7. _render() Retrieves Sections
   - $layout_data['content'] = captured HTML
   - $layout_data['additional_css'] = get_css()
   - $layout_data['additional_js'] = get_js() + base_url_script()

8. Master Layout Loads
   File: application/views/users/master_layout.php
   - Receives $layout_data array
   - Injects $content into content area
   - Injects $additional_css into <head>
   - Injects $additional_js at end of <body>

9. Final HTML Generated
   <!DOCTYPE html>
   <html>
   <head>
       <link> Bootstrap CDN
       <style> Sidebar/Topnav CSS </style>
       <style> .status-completed { ... } </style> ← $additional_css
   </head>
   <body>
       <div class="sidebar">...</div>
       <nav class="topbar">...</nav>
       <div class="content">
           <h1>Completed Payments</h1> ← $content
           <table>...</table>
       </div>
       <footer>...</footer>
       <script src="jquery.js"></script>
       <script>var base_url = "...";</script>
       <script> $('#projectsTable').DataTable(); </script> ← $additional_js
   </body>
   </html>

10. Browser Renders Page
    - Sidebar visible with orange gradient
    - Completed payments table displayed
    - DataTable initialized
    - All features working
```

---

## Usage Examples

### Example 1: Simple Page with Table

```php
<?php
// No custom CSS needed
?>

<h1 class="h3 mb-2 text-gray-800">Active Projects</h1>

<div class="card shadow mb-4">
    <div class="card-body">
        <table id="projectsTable" class="table table-bordered">
            <thead>
                <tr>
                    <th>ID</th>
                    <th>Project Name</th>
                    <th>Status</th>
                </tr>
            </thead>
            <tbody>
                <?php foreach ($projects as $project): ?>
                    <tr>
                        <td><?php echo $project['id']; ?></td>
                        <td><?php echo $project['project_name']; ?></td>
                        <td><?php echo $project['status']; ?></td>
                    </tr>
                <?php endforeach; ?>
            </tbody>
        </table>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    $('#projectsTable').DataTable();
});
</script>
<?php end_js(); ?>
```

### Example 2: Page with Custom CSS and Charts

```php
<?php start_css(); ?>
<style>
.chart-container {
    position: relative;
    height: 400px;
}
.custom-badge {
    background: linear-gradient(90deg, #F25C05, #d94d00);
    color: white;
    padding: 8px 15px;
    border-radius: 20px;
}
</style>
<?php end_css(); ?>

<h1>Dashboard</h1>

<div class="row">
    <div class="col-xl-8">
        <div class="chart-container">
            <canvas id="myChart"></canvas>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    // Chart.js initialization
    var ctx = document.getElementById('myChart').getContext('2d');
    var chartData = <?php echo json_encode($chart_data); ?>;

    var myChart = new Chart(ctx, {
        type: 'line',
        data: {
            labels: chartData.labels,
            datasets: [{
                label: 'Revenue',
                data: chartData.values,
                borderColor: '#F25C05',
                tension: 0.1
            }]
        },
        options: {
            responsive: true,
            maintainAspectRatio: false
        }
    });
});
</script>
<?php end_js(); ?>
```

### Example 3: Page with AJAX Form

```php
<h1>Send Message</h1>

<div class="card shadow mb-4">
    <div class="card-body">
        <form id="messageForm">
            <div class="mb-3">
                <label class="form-label">Category</label>
                <select name="category" class="form-control" required>
                    <option value="general">General Inquiry</option>
                    <option value="support">Support</option>
                    <option value="billing">Billing</option>
                </select>
            </div>
            <div class="mb-3">
                <label class="form-label">Message</label>
                <textarea name="message" class="form-control" rows="5" required></textarea>
            </div>
            <button type="submit" class="btn btn-primary">Send Message</button>
        </form>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    $('#messageForm').on('submit', function(e) {
        e.preventDefault();

        $.ajax({
            url: base_url + 'users/send_message',  // Uses injected base_url variable
            type: 'POST',
            data: $(this).serialize(),
            dataType: 'json',
            success: function(response) {
                if (response.status === 'success') {
                    showSuccess('Success!', 'Message sent successfully.');  // From user-panel.js
                    $('#messageForm')[0].reset();
                } else {
                    showError('Error', 'Failed to send message.');
                }
            },
            error: function() {
                showError('Error', 'An error occurred.');
            }
        });
    });
});
</script>
<?php end_js(); ?>
```

---

## Adding New Pages

### Step 1: Create View File

**File**: `application/views/users/my_new_page.php`

```php
<?php start_css(); ?>
<style>
/* Page-specific CSS (optional) */
.custom-class {
    color: #F25C05;
}
</style>
<?php end_css(); ?>

<!-- Your page content here -->
<h1 class="h3 mb-2 text-gray-800">My New Page</h1>

<div class="card shadow mb-4">
    <div class="card-body">
        <p>Page content goes here</p>
    </div>
</div>

<?php start_js(); ?>
<script>
// Page-specific JavaScript (optional)
$(document).ready(function() {
    console.log('Page loaded');
});
</script>
<?php end_js(); ?>
```

### Step 2: Create Controller Method

**File**: `application/controllers/Users.php`

```php
public function my_new_page()
{
    // Prepare data
    $data['title'] = 'Arknox | My New Page';
    $data['some_data'] = $this->Some_model->get_data();

    // Render with master layout
    $this->_render('users/my_new_page', $data);
}
```

### Step 3: Add to Sidebar (Optional)

**File**: `application/views/users/master_layout.php`

Find the sidebar section and add:

```php
<li class="sidebar-nav-item">
    <a class="sidebar-nav-link <?php echo ($current_segment == 'my_new_page') ? 'active' : ''; ?>"
       href="<?php echo base_url('users/my_new_page'); ?>">
        <i class="fas fa-file"></i>
        <span>My New Page</span>
    </a>
</li>
```

### Step 4: Test

```
http://localhost/arknox/arknox20-10-25/users/my_new_page
```

**That's it!** Your new page automatically gets:
- ✅ Sidebar
- ✅ Top navigation
- ✅ Footer
- ✅ All CDN libraries (Bootstrap, jQuery, DataTables, etc.)
- ✅ User-panel.js utilities
- ✅ Consistent styling

---

## Troubleshooting

### Issue 1: Blank Page

**Symptoms**: Page loads but shows nothing

**Causes & Fixes**:
1. **Layout helper not loaded**
   - Check controller constructor has: `$this->load->helper('layout');`

2. **Using load->view() instead of _render()**
   - Change: `$this->load->view('users/page', $data);`
   - To: `$this->_render('users/page', $data);`

3. **PHP errors**
   - Check: `application/logs/` for error details
   - Enable error display in development: `ini_set('display_errors', 1);`

---

### Issue 2: CSS Not Applying

**Symptoms**: Page styles missing or incorrect

**Causes & Fixes**:
1. **Forgot start_css() / end_css()**
   ```php
   <?php start_css(); ?>
   <style>
   /* Your CSS */
   </style>
   <?php end_css(); ?>
   ```

2. **CSS cached in browser**
   - Hard refresh: `Ctrl + Shift + R` (Windows) or `Cmd + Shift + R` (Mac)
   - Clear browser cache

3. **Bootstrap CDN not loading**
   - Check browser console (F12) → Network tab
   - Verify internet connection

---

### Issue 3: JavaScript Errors

**Symptoms**: DataTables not working, charts not showing

**Causes & Fixes**:
1. **base_url not defined**
   - Ensure `_render()` includes: `get_js() . base_url_script()`
   - Check browser console: `console.log(base_url);`

2. **jQuery not loaded**
   - Check Network tab in browser console
   - Verify master_layout.php has jQuery CDN before other scripts

3. **Forgot start_js() / end_js()**
   ```php
   <?php start_js(); ?>
   <script>
   // Your JavaScript
   </script>
   <?php end_js(); ?>
   ```

4. **Script order matters**
   - jQuery must load before DataTables
   - Chart.js must load before chart initialization
   - Check master_layout.php script order

---

### Issue 4: Sidebar Not Showing

**Symptoms**: No sidebar visible

**Causes & Fixes**:
1. **master_layout.php missing**
   - Verify file exists: `application/views/users/master_layout.php`

2. **CSS not loaded**
   - Check master_layout.php has sidebar styles in `<style>` tag

3. **JavaScript toggle issue**
   - Check browser console for errors
   - Verify user-panel.js is loaded

---

### Issue 5: Call to undefined function start_css()

**Symptoms**: Error message about undefined function

**Fix**: Load layout helper in controller constructor

```php
public function __construct()
{
    parent::__construct();
    // ... other code ...
    $this->load->helper('layout');  // ADD THIS LINE
}
```

---

### Issue 6: Data Not Displaying

**Symptoms**: Page loads but variables show as empty

**Causes & Fixes**:
1. **Data not passed to _render()**
   ```php
   // Wrong
   $data['items'] = $this->Model->get_items();
   $this->_render('users/page');  // Missing $data parameter

   // Correct
   $data['items'] = $this->Model->get_items();
   $this->_render('users/page', $data);
   ```

2. **Variable name mismatch**
   ```php
   // Controller
   $data['payments'] = ...;

   // View - must match
   <?php foreach ($payments as $payment): ?>
   ```

---

## Best Practices

### 1. Always Use _render()

```php
// ❌ DON'T DO THIS
public function my_page() {
    $this->load->view('users/my_page', $data);
}

// ✅ DO THIS
public function my_page() {
    $this->_render('users/my_page', $data);
}
```

### 2. Set Page Title

```php
public function my_page() {
    $data['title'] = 'Arknox | My Page Title';  // Always set title
    $this->_render('users/my_page', $data);
}
```

### 3. Use Layout Helper Functions

```php
// ❌ DON'T DO THIS
<style>
.my-class { color: red; }
</style>

// ✅ DO THIS
<?php start_css(); ?>
<style>
.my-class { color: red; }
</style>
<?php end_css(); ?>
```

### 4. Use Shared JavaScript Functions

```php
// Available in user-panel.js:
showSuccess(title, message)      // SweetAlert success
showError(title, message)        // SweetAlert error
showConfirm(title, message, callback)  // SweetAlert confirm
initDataTable(selector, options) // Initialize DataTable
fetchUnreadMessages()            // Auto-called, refreshes messages

// Usage in your view:
<?php start_js(); ?>
<script>
$('#myForm').submit(function() {
    // ... AJAX call ...
    if (success) {
        showSuccess('Done!', 'Item saved successfully.');
    }
});
</script>
<?php end_js(); ?>
```

### 5. Use base_url Variable

```php
// ❌ DON'T DO THIS
$.ajax({
    url: '<?php echo base_url("users/save"); ?>'  // PHP in JavaScript
});

// ✅ DO THIS
$.ajax({
    url: base_url + 'users/save'  // Pure JavaScript
});
```

---

## Performance Tips

### 1. CDN Benefits
All libraries load from CDN:
- Faster than local files (optimized servers)
- Cached across websites (user may already have it)
- Reduces your server bandwidth

### 2. Browser Caching
Master layout loads once, then cached:
- Sidebar CSS/HTML cached
- Topnav CSS/HTML cached
- Only page content changes

### 3. Minification
CDN libraries are pre-minified:
- Smaller file sizes
- Faster load times

---

## Files Created/Modified

### Created
```
application/views/users/master_layout.php (NEW)
application/helpers/layout_helper.php (NEW)
assets/js/user-panel.js (NEW)
```

### Modified
```
application/controllers/Users.php (added _render() method)
application/controllers/Dashboard.php (added _render() method)
application/views/users/dashboard.php (refactored)
application/views/users/sendmessage.php (refactored)
application/views/users/adminmessage.php (refactored)
application/views/users/active_projects.php (refactored)
application/views/users/complete_projects.php (refactored)
application/views/users/hold_projects.php (refactored)
application/views/users/pending_payment.php (refactored)
application/views/users/completed_payment.php (refactored)
```

---

## Summary

The Master Layout System provides:

✅ **40-60% code reduction** in view files
✅ **Single source of truth** for sidebar, topnav, footer
✅ **CDN performance** - faster library loading
✅ **Easy maintenance** - update once, affects all pages
✅ **Clean separation** - content vs. structure
✅ **Shared utilities** - common JavaScript functions
✅ **Consistent design** - Bootstrap 5 throughout

**Key Concept**: Instead of each page being a complete sandwich, the master layout provides the bread (structure), and each view provides the filling (content).

---

**Generated**: <?php echo date('Y-m-d H:i:s'); ?>
**Version**: 1.0
**Framework**: CodeIgniter 3.x
**Bootstrap**: 5.1.3
