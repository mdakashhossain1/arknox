<?php
$CI =& get_instance();
$current_segment = $CI->uri->segment(2);
?>

<!-- Sidebar -->
<div class="sidebar-bootstrap" id="sidebar">
    <!-- Brand -->
    <a href="<?php echo base_url(); ?>" class="sidebar-brand text-decoration-none">
        <div class="sidebar-brand-icon">
            <i class="fas fa-user-circle"></i>
        </div>
        <div class="sidebar-brand-text">
            User Panel
        </div>
    </a>

    <!-- Dashboard -->
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'dashboard' || $current_segment == '') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/dashboard'); ?>">
                <i class="fas fa-tachometer-alt"></i>
                <span>Dashboard</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Book Call Section -->
    <div class="sidebar-heading">Book Call</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'sendmessage') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/sendmessage'); ?>">
                <i class="fas fa-phone-alt"></i>
                <span>Request a call back</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Messages Section -->
    <div class="sidebar-heading">Received Message</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'adminmessage') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/adminmessage'); ?>">
                <i class="fas fa-bell"></i>
                <span>Admin Message</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Projects Section -->
    <div class="sidebar-heading">Projects Settings</div>
    <?php
    $project_pages = ['active_projects', 'competed_projects', 'hold_projects'];
    $is_project_page = in_array($current_segment, $project_pages);
    ?>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo $is_project_page ? 'active' : 'collapsed'; ?>"
               href="#projectsCollapse"
               data-bs-toggle="collapse"
               aria-expanded="<?php echo $is_project_page ? 'true' : 'false'; ?>">
                <i class="fas fa-tasks"></i>
                <span>Projects</span>
                <i class="fas fa-chevron-down ms-auto" style="font-size: 0.75rem;"></i>
            </a>
            <div class="collapse <?php echo $is_project_page ? 'show' : ''; ?> sidebar-collapse"
                 id="projectsCollapse">
                <div class="sidebar-collapse-header">Projects</div>
                <a class="sidebar-collapse-item <?php echo ($current_segment == 'active_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/active_projects'); ?>">
                    Active Projects
                </a>
                <a class="sidebar-collapse-item <?php echo ($current_segment == 'competed_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/competed_projects'); ?>">
                    Completed Projects
                </a>
                <a class="sidebar-collapse-item <?php echo ($current_segment == 'hold_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/hold_projects'); ?>">
                    Hold Projects
                </a>
            </div>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Payments Section -->
    <div class="sidebar-heading">Payments</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'pending_payment') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/pending_payment'); ?>">
                <i class="fas fa-clock"></i>
                <span>Pending Payment</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'completed_payment') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/completed_payment'); ?>">
                <i class="fas fa-check-circle"></i>
                <span>Completed Payment</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Store Section -->
    <div class="sidebar-heading">Store</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'purchased-products') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/purchased-products'); ?>">
                <i class="fas fa-download"></i>
                <span>My Products</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link"
               href="<?php echo base_url('store'); ?>"
               target="_blank">
                <i class="fas fa-shopping-cart"></i>
                <span>Browse Store</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Database Monitor Section -->
    <div class="sidebar-heading">Database</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'db_monitor') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/db_monitor'); ?>">
                <i class="fas fa-database"></i>
                <span>DB Monitor</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'cost_probe') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/cost_probe'); ?>">
                <i class="fas fa-calculator"></i>
                <span>Check Hosting Cost</span>
            </a>
        </li>
    </ul>

    <hr class="sidebar-divider">

    <!-- Account Section -->
    <div class="sidebar-heading">Account</div>
    <ul class="sidebar-nav">
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'profile') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/profile'); ?>">
                <i class="fas fa-user"></i>
                <span>Profile</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'general_setting') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/general_setting'); ?>">
                <i class="fas fa-cog"></i>
                <span>Settings</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link <?php echo ($current_segment == 'profile_picture_update') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/profile_picture_update'); ?>">
                <i class="fas fa-camera"></i>
                <span>Profile Picture</span>
            </a>
        </li>
        <li class="sidebar-nav-item">
            <a class="sidebar-nav-link"
               href="<?php echo base_url('login/logout'); ?>">
                <i class="fas fa-sign-out-alt"></i>
                <span>Logout</span>
            </a>
        </li>
    </ul>

    <div style="height: 50px;"></div> <!-- Bottom spacing -->
</div>

<!-- Sidebar Toggle Button (Mobile) -->
<button class="sidebar-toggler d-md-none" id="sidebarToggle" type="button">
    <i class="fas fa-bars"></i>
</button>

<!-- Sidebar Toggle Script -->
<script>
    document.addEventListener('DOMContentLoaded', function() {
        const sidebar = document.getElementById('sidebar');
        const sidebarToggle = document.getElementById('sidebarToggle');

        if (sidebarToggle) {
            sidebarToggle.addEventListener('click', function() {
                sidebar.classList.toggle('show');
            });

            // Close sidebar when clicking outside on mobile
            document.addEventListener('click', function(event) {
                if (window.innerWidth <= 768) {
                    if (!sidebar.contains(event.target) && !sidebarToggle.contains(event.target)) {
                        sidebar.classList.remove('show');
                    }
                }
            });
        }
    });
</script>
