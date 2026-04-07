<?php
$CI =& get_instance();
$current_segment = $CI->uri->segment(2);

// Active class builders — inline so they see $current_segment in scope
$nav_active  = 'bg-orange-500 text-white shadow-sm shadow-orange-300/40';
$nav_default = 'text-base-content hover:bg-base-200';
$sub_active  = 'text-orange-600 font-semibold bg-orange-50';
$sub_default = 'text-base-content/70 hover:bg-base-200 hover:text-base-content';
$nav_base    = 'flex items-center gap-3 px-3 py-2.5 rounded-xl text-sm font-medium transition-all duration-150 !no-underline';
$sub_base    = 'flex items-center gap-2 px-3 py-2 rounded-lg text-sm !no-underline transition-all duration-150';

// Page-group detection
$project_pages = ['startnew', 'activeprojects', 'competed_projects', 'hold_projects'];
$payment_pages = ['payment_pending', 'payment_completed'];
$manual_pages  = ['pending_payments', 'rejected_payments', 'success_payments', 'offline_payment_settings'];
$pages_section = ['faq', 'testimonials', 'portfolio_projects'];
$blog_pages    = ['blog_posts', 'add_blog_post', 'edit_blog_post', 'blog_categories', 'blog_tags'];
$store_pages   = ['store_products', 'add_store_product', 'edit_store_product', 'store_categories', 'store_orders'];
$seo_pages     = ['header', 'footeradd', 'jsonadd', 'robots', 'sitemap'];
$contact_pages = ['see_all_messages','see_all_new_messages','see_all_seen_messages','see_all_unseen_messages'];
$settings_pages= ['add_admin_view', 'general_setting_admin', 'email_testing'];

$is_project  = in_array($current_segment, $project_pages);
$is_payment  = in_array($current_segment, $payment_pages);
$is_manual   = in_array($current_segment, $manual_pages);
$is_pages    = in_array($current_segment, $pages_section) || $CI->uri->segment(1) === 'upload_banner';
$is_blog     = in_array($current_segment, $blog_pages);
$is_store    = in_array($current_segment, $store_pages);
$is_seo      = in_array($current_segment, $seo_pages);
$is_contact  = in_array($current_segment, $contact_pages);
$is_settings = in_array($current_segment, $settings_pages) ||
               (isset($_SERVER['REQUEST_URI']) && strpos($_SERVER['REQUEST_URI'], 'crontest') !== false);
$is_employee = ($current_segment === 'add_employee');
?>

<aside class="w-64 min-h-full bg-base-100 border-r border-base-200 flex flex-col select-none">

    <!-- ===== Brand ===== -->
    <a href="<?php echo base_url(); ?>"
       class="flex items-center gap-3 px-5 py-4 shrink-0 !no-underline
              bg-gradient-to-br from-orange-500 via-orange-600 to-orange-700
              hover:from-orange-600 hover:to-orange-800 transition-all duration-200">
        <div class="w-10 h-10 rounded-xl bg-white/20 flex items-center justify-center shrink-0">
            <i class="fas fa-shield-halved text-white text-lg drop-shadow"></i>
        </div>
        <div>
            <div class="text-white font-extrabold text-base tracking-widest uppercase leading-tight">Arknox</div>
            <div class="text-orange-200 text-[11px] font-medium tracking-wide">Admin Panel</div>
        </div>
    </a>

    <!-- ===== Scrollable Nav ===== -->
    <div class="flex-1 overflow-y-auto overflow-x-hidden py-2">
        <nav class="px-3 flex flex-col gap-0.5">

            <!-- Dashboard -->
            <a href="<?php echo base_url('admin/dashboard'); ?>"
               class="<?php echo $nav_base; ?> <?php echo $current_segment === 'dashboard' ? $nav_active : $nav_default; ?>">
                <span class="w-5 h-5 flex items-center justify-center shrink-0">
                    <i class="fas fa-gauge-high text-sm"></i>
                </span>
                Dashboard
            </a>

            <!-- ── Users ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Users</p>

            <a href="<?php echo base_url('admin/users'); ?>"
               class="<?php echo $nav_base; ?> <?php echo $current_segment === 'users' ? $nav_active : $nav_default; ?>">
                <span class="w-5 h-5 flex items-center justify-center shrink-0">
                    <i class="fas fa-users text-sm"></i>
                </span>
                All Users
            </a>

            <!-- ── Projects ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Projects</p>

            <details class="group/proj" <?php echo $is_project ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_project ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-diagram-project text-sm"></i>
                    </span>
                    <span class="flex-1">Projects</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/proj:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/startnew'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'startnew' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle-plus text-[10px] opacity-50"></i> Start New
                    </a>
                    <a href="<?php echo base_url('admin/activeprojects'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'activeprojects' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle-play text-[10px] opacity-50"></i> Active
                    </a>
                    <a href="<?php echo base_url('admin/competed_projects'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'competed_projects' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle-check text-[10px] opacity-50"></i> Completed
                    </a>
                    <a href="<?php echo base_url('admin/hold_projects'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'hold_projects' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle-pause text-[10px] opacity-50"></i> On Hold
                    </a>
                </div>
            </details>

            <!-- ── Payments ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Payments</p>

            <details class="group/pay" <?php echo $is_payment ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_payment ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-credit-card text-sm"></i>
                    </span>
                    <span class="flex-1">Online</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/pay:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/payment_pending'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'payment_pending' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-yellow-400"></i> Pending
                    </a>
                    <a href="<?php echo base_url('admin/payment_completed'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'payment_completed' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-green-400"></i> Completed
                    </a>
                </div>
            </details>

            <details class="group/man" <?php echo $is_manual ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_manual ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-money-bill-wave text-sm"></i>
                    </span>
                    <span class="flex-1">Offline</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/man:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/pending_payments'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'pending_payments' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-yellow-400"></i> Pending
                    </a>
                    <a href="<?php echo base_url('admin/rejected_payments'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'rejected_payments' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-red-400"></i> Rejected
                    </a>
                    <a href="<?php echo base_url('admin/success_payments'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'success_payments' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-green-400"></i> Success
                    </a>
                    <a href="<?php echo base_url('admin/offline_payment_settings'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'offline_payment_settings' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-blue-400"></i> Settings
                    </a>
                </div>
            </details>

            <!-- ── Content ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Content</p>

            <details class="group/pgs" <?php echo $is_pages ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_pages ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-file-lines text-sm"></i>
                    </span>
                    <span class="flex-1">Pages</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/pgs:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('upload_banner'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $CI->uri->segment(1) === 'upload_banner' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-image text-[10px] opacity-50"></i> Home Banner
                    </a>
                    <a href="<?php echo base_url('admin/faq'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'faq' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle-question text-[10px] opacity-50"></i> FAQ
                    </a>
                    <a href="<?php echo base_url('admin/testimonials'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'testimonials' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-quote-right text-[10px] opacity-50"></i> Testimonials
                    </a>
                    <a href="<?php echo base_url('admin/portfolio_projects'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'portfolio_projects' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-briefcase text-[10px] opacity-50"></i> Portfolio
                    </a>
                </div>
            </details>

            <details class="group/blg" <?php echo $is_blog ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_blog ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-rss text-sm"></i>
                    </span>
                    <span class="flex-1">Blog</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/blg:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/blog_posts'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'blog_posts' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-newspaper text-[10px] opacity-50"></i> All Posts
                    </a>
                    <a href="<?php echo base_url('admin/add_blog_post'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'add_blog_post' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-plus text-[10px] opacity-50"></i> Add Post
                    </a>
                    <a href="<?php echo base_url('admin/blog_categories'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'blog_categories' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-tags text-[10px] opacity-50"></i> Categories
                    </a>
                    <a href="<?php echo base_url('admin/blog_tags'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'blog_tags' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-tag text-[10px] opacity-50"></i> Tags
                    </a>
                </div>
            </details>

            <details class="group/str" <?php echo $is_store ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_store ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-shop text-sm"></i>
                    </span>
                    <span class="flex-1">Store</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/str:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/store_products'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'store_products' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-box text-[10px] opacity-50"></i> Products
                    </a>
                    <a href="<?php echo base_url('admin/add_store_product'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'add_store_product' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-plus text-[10px] opacity-50"></i> Add Product
                    </a>
                    <a href="<?php echo base_url('admin/store_categories'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'store_categories' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-layer-group text-[10px] opacity-50"></i> Categories
                    </a>
                    <a href="<?php echo base_url('admin/store_orders'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'store_orders' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-bag-shopping text-[10px] opacity-50"></i> Orders
                    </a>
                </div>
            </details>

            <!-- ── SEO ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">SEO</p>

            <details class="group/seo" <?php echo $is_seo ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_seo ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-magnifying-glass-chart text-sm"></i>
                    </span>
                    <span class="flex-1">SEO &amp; Meta</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/seo:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/header'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'header' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-code text-[10px] opacity-50"></i> Header Tags
                    </a>
                    <a href="<?php echo base_url('admin/footeradd'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'footeradd' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-code text-[10px] opacity-50"></i> Footer Tags
                    </a>
                    <a href="<?php echo base_url('admin/jsonadd'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'jsonadd' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-brackets-curly text-[10px] opacity-50"></i> JSON Schema
                    </a>
                    <a href="<?php echo base_url('admin/robots'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'robots' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-robot text-[10px] opacity-50"></i> Robots.txt
                    </a>
                    <a href="<?php echo base_url('admin/sitemap'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'sitemap' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-sitemap text-[10px] opacity-50"></i> Sitemap.xml
                    </a>
                </div>
            </details>

            <!-- ── Communication ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Communication</p>

            <details class="group/msg" <?php echo $is_contact ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_contact ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-envelope text-sm"></i>
                    </span>
                    <span class="flex-1">Messages</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/msg:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/see_all_messages'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'see_all_messages' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-inbox text-[10px] opacity-50"></i> All Messages
                    </a>
                    <a href="<?php echo base_url('admin/see_all_new_messages'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'see_all_new_messages' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-blue-400"></i> New
                    </a>
                    <a href="<?php echo base_url('admin/see_all_seen_messages'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'see_all_seen_messages' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-green-400"></i> Seen
                    </a>
                    <a href="<?php echo base_url('admin/see_all_unseen_messages'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'see_all_unseen_messages' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-circle text-[10px] text-gray-400"></i> Unseen
                    </a>
                </div>
            </details>

            <!-- ── Administration ── -->
            <p class="text-[10px] font-bold uppercase tracking-widest text-base-content/40 mt-3 mb-0.5 px-1">Administration</p>

            <details class="group/set" <?php echo $is_settings ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_settings ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-gears text-sm"></i>
                    </span>
                    <span class="flex-1">Settings</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/set:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/add_admin_view'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'add_admin_view' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-user-plus text-[10px] opacity-50"></i> Add Admins
                    </a>
                    <a href="<?php echo base_url('admin/general_setting_admin'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'general_setting_admin' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-sliders text-[10px] opacity-50"></i> General
                    </a>
                    <a href="<?php echo base_url('crontest'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $CI->uri->segment(1) === 'crontest' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-clock-rotate-left text-[10px] opacity-50"></i> Cron Testing
                    </a>
                    <a href="<?php echo base_url('admin/email_testing'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $current_segment === 'email_testing' ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-envelope-open-text text-[10px] opacity-50"></i> Email Testing
                    </a>
                </div>
            </details>

            <details class="group/emp" <?php echo $is_employee ? 'open' : ''; ?>>
                <summary class="<?php echo $nav_base; ?> <?php echo $is_employee ? 'bg-base-200' : $nav_default; ?> cursor-pointer list-none">
                    <span class="w-5 h-5 flex items-center justify-center shrink-0">
                        <i class="fas fa-id-badge text-sm"></i>
                    </span>
                    <span class="flex-1">Employee</span>
                    <i class="fas fa-chevron-right text-[10px] opacity-40 transition-transform duration-200 group-open/emp:rotate-90"></i>
                </summary>
                <div class="mt-1 ml-3 pl-3 border-l-2 border-orange-300/60 flex flex-col gap-0.5 pb-1">
                    <a href="<?php echo base_url('admin/add_employee'); ?>"
                       class="<?php echo $sub_base; ?> <?php echo $is_employee ? $sub_active : $sub_default; ?>">
                        <i class="fas fa-users-gear text-[10px] opacity-50"></i> Manage
                    </a>
                </div>
            </details>

        </nav>
    </div>
    <!-- ===== End Nav ===== -->

    <!-- ===== Footer ===== -->
    <div class="shrink-0 border-t border-base-200">
        <a href="<?php echo base_url('login/logout'); ?>"
           class="flex items-center gap-3 px-5 py-3.5 text-sm font-medium text-error
                  hover:bg-red-50 transition-colors duration-150 !no-underline">
            <i class="fas fa-right-from-bracket w-4 text-center"></i>
            Logout
        </a>
        <div class="flex items-center justify-between px-5 py-2.5 bg-base-200/60">
            <span class="text-[10px] text-base-content/40 font-medium uppercase tracking-widest">Arknox Admin</span>
            <span class="badge badge-sm badge-ghost text-[10px] border border-orange-300 text-orange-500">v1.0</span>
        </div>
    </div>

</aside>
