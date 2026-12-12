<ul class="navbar-nav bg-gradient-primary sidebar sidebar-dark accordion" id="accordionSidebar">

    <!-- Sidebar - Brand -->
    <a class="sidebar-brand d-flex align-items-center justify-content-center" href="<?php echo base_url(); ?>">
        <div class="sidebar-brand-icon rotate-n-15">
            <i class="fas fa-laugh-wink"></i>
        </div>
        <div class="sidebar-brand-text mx-3">Admin <sup>Arknox</sup></div>
    </a>

    <!-- Divider -->
    <hr class="sidebar-divider my-0">

    <!-- Nav Item - Dashboard -->
    <?php
    $CI =& get_instance();
    $current_segment = $CI->uri->segment(2);
    ?>
    <li class="nav-item <?php echo ($current_segment == 'dashboard' || $current_segment == '') ? 'active' : ''; ?>">
        <a class="nav-link" href="<?php echo base_url('admin/dashboard'); ?>">
            <i class="fas fa-fw fa-tachometer-alt"></i>
            <span>Dashboard</span></a>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Users
    </div>

    <!-- Nav Item - Tables -->
    <li class="nav-item <?php echo ($current_segment == 'users') ? 'active' : ''; ?>">
        <a class="nav-link" href="<?php echo base_url('admin/users'); ?>">
            <i class="fas fa-fw fa-user"></i>
            <span>All users</span></a>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        projects settings
    </div>


    <!-- Nav Item - Pages Collapse Menu -->
    <?php
    $project_pages = ['startnew', 'activeprojects', 'competed_projects', 'hold_projects'];
    $is_project_page = in_array($current_segment, $project_pages);
    ?>
    <li class="nav-item <?php echo $is_project_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_project_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseTwo"
            aria-expanded="<?php echo $is_project_page ? 'true' : 'false'; ?>" aria-controls="collapseTwo">
            <i class="fas fa-fw fa-tasks"></i>
            <span>projects</span>
        </a>
        <div id="collapseTwo" class="collapse <?php echo $is_project_page ? 'show' : ''; ?>" aria-labelledby="headingTwo" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Projects setting</h6>
                <a class="collapse-item <?php echo ($current_segment == 'startnew') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/startnew') ?>">Start a new project</a>
                <a class="collapse-item <?php echo ($current_segment == 'activeprojects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/activeprojects') ?>">Active projects</a>
                <a class="collapse-item <?php echo ($current_segment == 'competed_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/competed_projects') ?>">Completed projects</a>
                <a class="collapse-item <?php echo ($current_segment == 'hold_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/hold_projects') ?>">Hold projects</a>
            </div>
        </div>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Payment settings
    </div>

    <!-- Nav Item - Utilities Collapse Menu -->
    <?php
    $payment_pages = ['payment_pending', 'payment_completed'];
    $is_payment_page = in_array($current_segment, $payment_pages);
    ?>
    <li class="nav-item <?php echo $is_payment_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_payment_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseThree"
            aria-expanded="<?php echo $is_payment_page ? 'true' : 'false'; ?>" aria-controls="collapseThree">
            <i class="fas fa-fw fa-credit-card"></i>
            <span>Payment</span>
        </a>
        <div id="collapseThree" class="collapse <?php echo $is_payment_page ? 'show' : ''; ?>" aria-labelledby="headingUtilities" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Payment setting:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'payment_pending') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/payment_pending') ?>">All Pending Payments</a>
                <a class="collapse-item <?php echo ($current_segment == 'payment_completed') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/payment_completed') ?>">Payment completed</a>
            </div>
        </div>
    </li>

    <li class="nav-item <?php echo ($current_segment == 'seo_services') ? 'active' : ''; ?>">
        <a class="nav-link" href="<?php echo base_url('admin/seo_services') ?>">
            <i class="fas fa-fw fa-chart-line"></i>
            <span>SEO Services</span>
        </a>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Manual Payment settings
    </div>

    <!-- Nav Item - Utilities Collapse Menu -->
    <?php
    $manual_payment_pages = ['pending_payments', 'rejected_payments', 'success_payments', 'offline_payment_settings'];
    $is_manual_payment_page = in_array($current_segment, $manual_payment_pages);
    ?>
    <li class="nav-item <?php echo $is_manual_payment_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_manual_payment_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseUtilities"
            aria-expanded="<?php echo $is_manual_payment_page ? 'true' : 'false'; ?>" aria-controls="collapseUtilities">
            <i class="fas fa-fw fa-credit-card"></i>
            <span>Manual Payment</span>
        </a>
        <div id="collapseUtilities" class="collapse <?php echo $is_manual_payment_page ? 'show' : ''; ?>" aria-labelledby="headingUtilities" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Manual Payment setting:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'pending_payments') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/pending_payments') ?>">Manual payments</a>
                <a class="collapse-item <?php echo ($current_segment == 'rejected_payments') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/rejected_payments') ?>">Reject payments</a>
                <a class="collapse-item <?php echo ($current_segment == 'success_payments') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/success_payments') ?>">Success payments</a>
                <a class="collapse-item <?php echo ($current_segment == 'offline_payment_settings') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/offline_payment_settings') ?>">Offline payment settings</a>
            </div>
        </div>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Pages settings
    </div>

    <!-- Nav Item - Pages Collapse Menu -->
    <?php
    $pages_section = ['faq', 'testimonials', 'portfolio_projects'];
    $is_pages_section = in_array($current_segment, $pages_section) ||
                        (isset($_SERVER['REQUEST_URI']) && strpos($_SERVER['REQUEST_URI'], 'ImageController/upload_image') !== false);
    ?>
    <li class="nav-item <?php echo $is_pages_section ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_pages_section ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapsePages"
            aria-expanded="<?php echo $is_pages_section ? 'true' : 'false'; ?>" aria-controls="collapsePages">
            <i class="fas fa-fw fa-folder"></i>
            <span>Pages</span>
        </a>
        <div id="collapsePages" class="collapse <?php echo $is_pages_section ? 'show' : ''; ?>" aria-labelledby="headingPages" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Home section:</h6>
                <a class="collapse-item <?php echo (isset($_SERVER['REQUEST_URI']) && strpos($_SERVER['REQUEST_URI'], 'ImageController/upload_image') !== false) ? 'active' : ''; ?>"
                   href="<?php echo base_url('ImageController/upload_image') ?>">Home banner</a>
                <a class="collapse-item <?php echo ($current_segment == 'faq') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/faq') ?>">Add Faq</a>
                <a class="collapse-item <?php echo ($current_segment == 'testimonials') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/testimonials') ?>">Testimonials</a>
                <a class="collapse-item <?php echo ($current_segment == 'portfolio_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/portfolio_projects') ?>">Portfolio Projects</a>
            </div>
        </div>
    </li>

    <!-- Divider -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Blog Management
    </div>

    <!-- Nav Item - Blog Collapse Menu -->
    <?php
    $blog_pages = ['blog_posts', 'add_blog_post', 'edit_blog_post', 'blog_categories', 'blog_tags'];
    $is_blog_page = in_array($current_segment, $blog_pages);
    ?>
    <li class="nav-item <?php echo $is_blog_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_blog_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseBlog"
            aria-expanded="<?php echo $is_blog_page ? 'true' : 'false'; ?>" aria-controls="collapseBlog">
            <i class="fas fa-fw fa-blog"></i>
            <span>Blog</span>
        </a>
        <div id="collapseBlog" class="collapse <?php echo $is_blog_page ? 'show' : ''; ?>" aria-labelledby="headingBlog" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Blog Management:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'blog_posts') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/blog_posts') ?>">All Posts</a>
                <a class="collapse-item <?php echo ($current_segment == 'add_blog_post') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/add_blog_post') ?>">Add New Post</a>
                <a class="collapse-item <?php echo ($current_segment == 'blog_categories') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/blog_categories') ?>">Categories</a>
                <a class="collapse-item <?php echo ($current_segment == 'blog_tags') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/blog_tags') ?>">Tags</a>
            </div>
        </div>
    </li>

    <!-- Store Management -->
    <hr class="sidebar-divider">

    <!-- Heading -->
    <div class="sidebar-heading">
        Store Management
    </div>

    <!-- Nav Item - Store Collapse Menu -->
    <?php
    $store_pages = ['store_products', 'add_store_product', 'edit_store_product', 'store_categories', 'store_orders'];
    $is_store_page = in_array($current_segment, $store_pages);
    ?>
    <li class="nav-item <?php echo $is_store_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_store_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseStore"
            aria-expanded="<?php echo $is_store_page ? 'true' : 'false'; ?>" aria-controls="collapseStore">
            <i class="fas fa-fw fa-store"></i>
            <span>Store</span>
        </a>
        <div id="collapseStore" class="collapse <?php echo $is_store_page ? 'show' : ''; ?>" aria-labelledby="headingStore" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Store Management:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'store_products') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/store_products') ?>">All Products</a>
                <a class="collapse-item <?php echo ($current_segment == 'add_store_product') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/add_store_product') ?>">Add New Product</a>
                <a class="collapse-item <?php echo ($current_segment == 'store_categories') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/store_categories') ?>">Categories</a>
                <a class="collapse-item <?php echo ($current_segment == 'store_orders') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/store_orders') ?>">Orders</a>
            </div>
        </div>
    </li>

    <!-- Seo -->
    <hr class="sidebar-divider d-none d-md-block">

    <!-- Heading -->
    <div class="sidebar-heading">
        Seo settings
    </div>

    <!-- Nav Item - Pages Collapse Menu -->
    <?php
    $seo_pages = ['header', 'footeradd', 'jsonadd', 'robots', 'sitemap'];
    $is_seo_page = in_array($current_segment, $seo_pages);
    ?>
    <li class="nav-item <?php echo $is_seo_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_seo_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseOne"
            aria-expanded="<?php echo $is_seo_page ? 'true' : 'false'; ?>" aria-controls="collapseOne">
            <i class="fab fa-fw fa-chrome"></i>
            <span>Seo</span>
        </a>
        <div id="collapseOne" class="collapse <?php echo $is_seo_page ? 'show' : ''; ?>" aria-labelledby="headingPages" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Seo setting:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'header') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/header') ?>">Website Header</a>
                <a class="collapse-item <?php echo ($current_segment == 'footeradd') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/footeradd') ?>">Website Footer</a>
                <a class="collapse-item <?php echo ($current_segment == 'jsonadd') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/jsonadd') ?>">Json schema tag</a>
                <div class="collapse-divider"></div>
                <h6 class="collapse-header">Google crawler:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'robots') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/robots') ?>">Robot.txt</a>
                <a class="collapse-item <?php echo ($current_segment == 'sitemap') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/sitemap') ?>">Sitemap.xml</a>
            </div>
        </div>
    </li>

    <!-- Heading -->
    <div class="sidebar-heading">
        Contact Information
    </div>

    <!-- Nav Item - Pages Collapse Menu -->
    <?php
    $contact_pages = ['see_all_replay_messages', 'see_all_messages', 'see_all_new_messages',
                      'see_all_seen_messages', 'see_all_unseen_messages'];
    $is_contact_page = in_array($current_segment, $contact_pages);
    ?>
    <li class="nav-item <?php echo $is_contact_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_contact_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseSix"
            aria-expanded="<?php echo $is_contact_page ? 'true' : 'false'; ?>" aria-controls="collapseSix">
            <i class="fas fa-fw fa-paper-plane"></i>
            <span>Contact menu</span>
        </a>
        <div id="collapseSix" class="collapse <?php echo $is_contact_page ? 'show' : ''; ?>" aria-labelledby="headingPages" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Contact User:</h6>
                <a class="collapse-item" href="<?php echo base_url('admin/users') ?>">Send Messages</a>
                <a class="collapse-item <?php echo ($current_segment == 'see_all_replay_messages') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/see_all_replay_messages') ?>">Replay Messages</a>

                <div class="collapse-divider"></div>
                <h6 class="collapse-header">User messages:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'see_all_messages') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/see_all_messages') ?>">See All Messages</a>
                <a class="collapse-item <?php echo ($current_segment == 'see_all_new_messages') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/see_all_new_messages') ?>">New messages</a>
                <a class="collapse-item <?php echo ($current_segment == 'see_all_seen_messages') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/see_all_seen_messages') ?>">Seen messages</a>
                <a class="collapse-item <?php echo ($current_segment == 'see_all_unseen_messages') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/see_all_unseen_messages') ?>">Unseen messages</a>
            </div>
        </div>
    </li>

    <!-- Heading -->
    <div class="sidebar-heading">
        Admin settings
    </div>

    <!-- Nav Item - Pages Collapse Menu -->
    <?php
    $admin_settings_pages = ['add_admin_view', 'general_setting_admin'];
    $is_admin_settings_page = in_array($current_segment, $admin_settings_pages) ||
                              (isset($_SERVER['REQUEST_URI']) && strpos($_SERVER['REQUEST_URI'], 'crontest') !== false);
    ?>
    <li class="nav-item <?php echo $is_admin_settings_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_admin_settings_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseFour"
            aria-expanded="<?php echo $is_admin_settings_page ? 'true' : 'false'; ?>" aria-controls="collapseFour">
            <i class="fas fa-fw fa-cogs"></i>
            <span>Admin settings</span>
        </a>
        <div id="collapseFour" class="collapse <?php echo $is_admin_settings_page ? 'show' : ''; ?>" aria-labelledby="headingPages" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Admin section:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'add_admin_view') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/add_admin_view') ?>">Add Admins</a>
                <div class="collapse-divider"></div>
                <h6 class="collapse-header">General settings:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'general_setting_admin') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/general_setting_admin') ?>">General setting</a>
                <div class="collapse-divider"></div>
                <h6 class="collapse-header">System Tasks:</h6>
                <a class="collapse-item <?php echo (isset($_SERVER['REQUEST_URI']) && strpos($_SERVER['REQUEST_URI'], 'crontest') !== false) ? 'active' : ''; ?>"
                   href="<?php echo base_url('crontest') ?>">Cron Job Testing</a>
                <a class="collapse-item <?php echo ($current_segment == 'email_testing') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/email_testing') ?>">Email Template Testing</a>
            </div>
        </div>
    </li>

    <!-- Heading -->
    <div class="sidebar-heading">
        Employee settings
    </div>

    <!-- Nav Item - Employee Management -->
    <?php
    $employee_pages = ['add_employee'];
    $is_employee_page = in_array($current_segment, $employee_pages);
    ?>
    <li class="nav-item <?php echo $is_employee_page ? 'active' : ''; ?>">
        <a class="nav-link <?php echo $is_employee_page ? '' : 'collapsed'; ?>" href="#" data-toggle="collapse" data-target="#collapseFive"
            aria-expanded="<?php echo $is_employee_page ? 'true' : 'false'; ?>" aria-controls="collapseFive">
            <i class="fas fa-user-tie"></i>
            <span>Employee Management</span>
        </a>
        <div id="collapseFive" class="collapse <?php echo $is_employee_page ? 'show' : ''; ?>" aria-labelledby="headingPages" data-parent="#accordionSidebar">
            <div class="bg-white py-2 collapse-inner rounded">
                <h6 class="collapse-header">Employee Management:</h6>
                <a class="collapse-item <?php echo ($current_segment == 'add_employee') ? 'active' : ''; ?>"
                   href="<?php echo base_url('admin/add_employee') ?>">Manage Employees</a>
            </div>
        </div>
    </li>

    <li class="nav-item <?php echo ($current_segment == 'logout') ? 'active' : ''; ?>">
        <a class="nav-link" href="<?php echo base_url('login/logout'); ?>">
            <i class="fas fa-fw fa-sign-out-alt"></i>
            <span>Logout</span></a>
    </li>


    <!-- Sidebar Toggler (Sidebar) -->
    <div class="text-center d-none d-md-inline">
        <button class="rounded-circle border-0" id="sidebarToggle"></button>
    </div>

</ul>