    <!-- Premium Glassmorphic Navbar -->
    <div class="navbar-container">
        <nav class="navbar navbar-expand-lg navbar-glass sticky-top">
            <div class="container-fluid navbar-inner">
                <!-- Left: Website Logo with Hover Effect -->
                <a class="navbar-brand logo-wrapper" href="<?php echo base_url(); ?>">
                    <img src="<?php echo base_url('assets/images/log.svg'); ?>" alt="Logo" class="img-fluid navbar-logo">
                </a>

                <!-- Center: Premium Contact Badge -->
                <div class="navbar-center">
                    <a href="tel:+918787388949" class="contact-badge" aria-label="Call +918787388949">
                        <span class="contact-icon">📞</span>
                        <span class="contact-text">+91-8787388949</span>
                    </a>
                </div>

                <!-- Right: Glassmorphic Mobile Toggle -->
                <button class="navbar-toggler glass-toggler" type="button" data-bs-toggle="collapse" data-bs-target="#mobileNav"
                    aria-controls="mobileNav" aria-expanded="false" aria-label="Toggle navigation">
                    <span class="toggler-line"></span>
                    <span class="toggler-line"></span>
                    <span class="toggler-line"></span>
                </button>

                <!-- Navigation Menu with Glass Effect -->
                <div class="collapse navbar-collapse" id="mobileNav">
                    <ul class="navbar-nav ms-auto mb-2 mb-lg-0 nav-links-wrapper">
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url(); ?>">
                                <span class="nav-text">Home</span>
                            </a>
                        </li>
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url('home/about'); ?>">
                                <span class="nav-text">About</span>
                            </a>
                        </li>
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url('ceo'); ?>">
                                <span class="nav-text">CEO</span>
                            </a>
                        </li>
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url('blog'); ?>">
                                <span class="nav-text">Blog</span>
                            </a>
                        </li>
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url('store'); ?>">
                                <span class="nav-text">Store</span>
                            </a>
                        </li>
                        <li class="nav-item">
                            <a class="nav-link nav-link-glass" href="<?php echo base_url('contact'); ?>">
                                <span class="nav-text">Contact</span>
                            </a>
                        </li>
                    </ul>

                    <!-- Premium Glassmorphic Buttons / User Menu -->
                    <div class="d-flex flex-column flex-lg-row auth-buttons-wrapper">
                        <?php if (!$this->session->userdata('logged_in')): ?>
                            <!-- Register and Login buttons -->
                            <a href="<?php echo base_url('register'); ?>" class="button me-lg-2 mb-2 mb-lg-0">
                                Register
                            </a>
                            <a href="<?php echo base_url('login'); ?>" class="button-outline">
                                Login
                            </a>
                        <?php else: ?>
                            <!-- User Dropdown -->
                            <div class="dropdown">
                                <a class="button dropdown-toggle" href="#" role="button"
                                   id="userDropdown" data-bs-toggle="dropdown" aria-expanded="false">
                                    <span class="d-none d-md-inline"><?php echo $this->session->userdata('username') ?: $this->session->userdata('first_name'); ?></span>
                                    <span class="d-md-none">Menu</span>
                                </a>
                                <ul class="dropdown-menu dropdown-menu-glass dropdown-menu-end" aria-labelledby="userDropdown">
                                    <?php if ($this->session->userdata('user_role') == 'admin'): ?>
                                        <li><a class="dropdown-item dropdown-item-glass" href="<?php echo base_url('admin/dashboard'); ?>">Admin Dashboard</a></li>
                                    <?php else: ?>
                                        <li><a class="dropdown-item dropdown-item-glass" href="<?php echo base_url('users/dashboard'); ?>">Dashboard</a></li>
                                    <?php endif; ?>
                                    <li><hr class="dropdown-divider dropdown-divider-glass"></li>
                                    <li><a class="dropdown-item dropdown-item-glass" href="<?php echo base_url('login/logout'); ?>">Logout</a></li>
                                </ul>
                            </div>
                        <?php endif; ?>
                    </div>
                </div>
            </div>
        </nav>
    </div>