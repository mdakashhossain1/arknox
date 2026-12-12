<!-- Modern Footer Styles -->
<style>
    .modern-footer {
        background: linear-gradient(135deg, #1a1a1a 0%, #2d2d2d 50%, #1a1a1a 100%);
        position: relative;
        overflow: hidden;
    }

    .modern-footer::before {
        content: '';
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        height: 4px;
        background: linear-gradient(90deg, #F25C05 0%, #ff7a3d 50%, #F25C05 100%);
    }

    .modern-footer::after {
        content: '';
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background-image:
            linear-gradient(rgba(242, 92, 5, 0.03) 1px, transparent 1px),
            linear-gradient(90deg, rgba(242, 92, 5, 0.03) 1px, transparent 1px);
        background-size: 50px 50px;
        pointer-events: none;
    }

    .footer-content {
        position: relative;
        z-index: 1;
    }

    .footer-logo {
        margin-bottom: 25px;
        transition: transform 0.3s ease;
    }

    .footer-logo:hover {
        transform: scale(1.05);
    }

    .footer-heading {
        color: #fff;
        font-size: 20px;
        font-weight: 700;
        margin-bottom: 25px;
        position: relative;
        padding-bottom: 12px;
        text-transform: uppercase;
        letter-spacing: 1px;
    }

    .footer-heading::after {
        content: '';
        position: absolute;
        left: 0;
        bottom: 0;
        width: 50px;
        height: 3px;
        background: linear-gradient(90deg, #F25C05, transparent);
    }

    .footer-contact-list {
        list-style: none;
        padding: 0;
        margin-bottom: 25px;
    }

    .footer-contact-list li {
        margin-bottom: 15px;
        display: flex;
        align-items: center;
    }

    .footer-contact-list li i {
        margin-right: 12px;
        color: #F25C05;
        font-size: 16px;
        width: 20px;
    }

    .footer-contact-list a {
        color: rgba(255, 255, 255, 0.85);
        text-decoration: none;
        transition: all 0.3s ease;
        font-size: 15px;
        line-height: 1.6;
    }

    .footer-contact-list a:hover {
        color: #F25C05;
        padding-left: 5px;
    }

    .footer-social-media {
        list-style: none;
        padding: 0;
        margin: 25px 0;
        display: flex;
        gap: 8px;
        flex-wrap: nowrap;
        overflow-x: auto;
    }

    .footer-social-media li {
        display: inline-block;
        flex-shrink: 0;
    }

    .footer-social-icon {
        color: white;
        text-decoration: none;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 38px;
        height: 38px;
        border: 2px solid rgba(255, 255, 255, 0.2);
        border-radius: 50%;
        transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
        background: rgba(255, 255, 255, 0.05);
        backdrop-filter: blur(10px);
        font-size: 16px;
    }

    .footer-social-icon:hover {
        background: #F25C05;
        border-color: #F25C05;
        transform: translateY(-5px) scale(1.1);
        box-shadow: 0 8px 20px rgba(242, 92, 5, 0.4);
        color: white;
    }

    .footer-links-list {
        list-style: none;
        padding: 0;
    }

    .footer-links-list li {
        margin-bottom: 12px;
    }

    .footer-links-list a {
        color: rgba(255, 255, 255, 0.75);
        text-decoration: none;
        transition: all 0.3s ease;
        font-size: 15px;
        display: inline-block;
        position: relative;
        line-height: 1.8;
    }

    .footer-links-list a::before {
        content: '';
        position: absolute;
        bottom: -2px;
        left: 0;
        width: 0;
        height: 2px;
        background: #F25C05;
        transition: width 0.3s ease;
    }

    .footer-links-list a:hover {
        color: #F25C05;
        padding-left: 8px;
    }

    .footer-links-list a:hover::before {
        width: 100%;
    }

    .footer-cert-list {
        list-style: none;
        padding: 0;
        display: flex;
        gap: 15px;
        flex-wrap: wrap;
    }

    .footer-cert-list li {
        display: inline-block;
    }

    .footer-cert-list a {
        display: block;
        transition: all 0.3s ease;
        border-radius: 8px;
        overflow: hidden;
        border: 2px solid rgba(255, 255, 255, 0.1);
        background: rgba(255, 255, 255, 0.05);
    }

    .footer-cert-list a:hover {
        transform: translateY(-5px);
        box-shadow: 0 10px 25px rgba(242, 92, 5, 0.3);
        border-color: #F25C05;
    }

    .footer-cert-list img {
        display: block;
        max-width: 100%;
        height: auto;
        transition: transform 0.3s ease;
    }

    .footer-cert-list a:hover img {
        transform: scale(1.05);
    }

    .footer-bottom {
        background: rgba(0, 0, 0, 0.3);
        border-top: 1px solid rgba(242, 92, 5, 0.2);
        padding: 20px 0;
        margin-top: 50px;
    }

    .footer-bottom p {
        margin: 0;
        color: rgba(255, 255, 255, 0.7);
        font-size: 14px;
        line-height: 1.6;
    }

    .footer-bottom a {
        color: #F25C05;
        text-decoration: none;
        transition: color 0.3s ease;
    }

    .footer-bottom a:hover {
        color: #ff7a3d;
    }

    .play-store-badge {
        display: inline-block;
        margin-top: 10px;
        transition: transform 0.3s ease;
    }

    .play-store-badge:hover {
        transform: scale(1.05);
    }

    .play-store-badge img {
        height: 50px;
        display: block;
    }

    @media (max-width: 768px) {
        .footer-heading::after {
            left: 50%;
            transform: translateX(-50%);
        }

        .footer-social-media {
            justify-content: center;
        }

        .footer-cert-list {
            justify-content: center;
        }

        .footer-links-list {
            text-align: center;
        }

        .footer-contact-list li {
            justify-content: center;
        }

        .footer-bottom p {
            font-size: 11px;
            line-height: 1.5;
        }
    }
</style>

<!-- Footer-Section start -->
<footer class="modern-footer" style="color: white; font-family: 'Karla', sans-serif; padding-top: 60px; padding-bottom: 0; margin-bottom: 0;">
    <div class="top_footer footer-content" id="contact">
        <!-- container start -->
        <div class="container">
            <!-- row start -->
            <div class="row text-center text-md-start">
                <!-- Column 1: Company Info -->
                <div class="col-12 col-md-6 col-lg-3 mb-4 mb-lg-0">
                    <div class="footer-company-info">
                        <div class="footer-logo">
                            <img src="<?php echo base_url('assets/images/footer.webp'); ?>" alt="Arknox Technology Logo" style="max-width: 180px;">
                        </div>
                        <h3 class="footer-heading" style="font-size: 18px;">Get In Touch</h3>
                        <ul class="footer-contact-list">
                            <li>
                                <i class="fas fa-envelope"></i>
                                <a href="mailto:support@Arknox.in">support@Arknox.in</a>
                            </li>
                            <li>
                                <i class="fas fa-phone-alt"></i>
                                <a href="tel:+918787388949" aria-label="Call +918787388949">+91-8787388949</a>
                            </li>
                        </ul>
                        <?php
                        // Load social media helper and get settings
                        $CI =& get_instance();
                        $CI->load->helper('social_media');
                        $social_settings = get_social_media_settings();
                        $active_links = get_active_social_media_links($social_settings);
                        ?>
                        <div style="margin-top: 30px;">
                            <h3 class="footer-heading" style="font-size: 18px;">Follow Us</h3>
                            <ul class="footer-social-media">
                                <?php if (!empty($active_links)): ?>
                                    <?php foreach ($active_links as $link): ?>
                                        <?php
                                        $url = $link['url'];
                                        // Special handling for phone numbers (WhatsApp)
                                        if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                                            $url = 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                                        }
                                        $icon = !empty($link['icon']) ? $link['icon'] : 'fas fa-link';
                                        ?>
                                        <li>
                                            <a href="<?php echo htmlspecialchars($url); ?>" target="_blank" class="footer-social-icon" title="<?php echo htmlspecialchars($link['platform']); ?>">
                                                <i class="<?php echo htmlspecialchars($icon); ?>"></i>
                                            </a>
                                        </li>
                                    <?php endforeach; ?>
                                <?php else: ?>
                                    <!-- Fallback to default ArKnox social media links if no custom links are set -->
                                    <li>
                                        <a href="https://www.facebook.com/people/Arknox-Technology/61567105649997/" class="footer-social-icon" title="Facebook">
                                            <i class="fab fa-facebook"></i>
                                        </a>
                                    </li>
                                    <li>
                                        <a href="https://x.com/arknoxindia?t=KA4dahA15TPnZYbKww0-_w&s=09" class="footer-social-icon" title="Twitter">
                                            <i class="fab fa-twitter"></i>
                                        </a>
                                    </li>
                                    <li>
                                        <a href="https://www.instagram.com/arknoxindia/" class="footer-social-icon" title="Instagram">
                                            <i class="fab fa-instagram"></i>
                                        </a>
                                    </li>
                                    <li>
                                        <a href="https://www.youtube.com/@arknoxtechnology" class="footer-social-icon" title="YouTube">
                                            <i class="fab fa-youtube"></i>
                                        </a>
                                    </li>
                                <?php endif; ?>
                            </ul>
                        </div>
                    </div>
                </div>

                <!-- Column 2: Quick Links -->
                <div class="col-12 col-md-6 col-lg-2 mb-4 mb-lg-0">
                    <div class="footer-links">
                        <h3 class="footer-heading">Quick Links</h3>
                        <ul class="footer-links-list">
                            <li><a href="<?php echo base_url(); ?>">Home</a></li>
                            <li><a href="<?php echo base_url('about'); ?>">About Us</a></li>
                            <li><a href="<?php echo base_url('services'); ?>">Services</a></li>
                            <li><a href="<?php echo base_url('portfolio'); ?>">Portfolio</a></li>
                            <li><a href="<?php echo base_url('testimonials'); ?>">Testimonials</a></li>
                            <li><a href="<?php echo base_url('contact'); ?>">Contact Us</a></li>
                        </ul>
                    </div>
                </div>

                <!-- Column 3: Additional Links -->
                <div class="col-12 col-md-6 col-lg-2 mb-4 mb-lg-0">
                    <div class="footer-links">
                        <h3 class="footer-heading">Resources</h3>
                        <ul class="footer-links-list">
                            <li><a href="<?php echo base_url('certificate'); ?>">Certificates</a></li>
                            <li><a href="<?php echo base_url('faq'); ?>">FAQs</a></li>
                            <li><a href="<?php echo base_url('privacy'); ?>">Privacy Policy</a></li>
                            <li><a href="<?php echo base_url('terms'); ?>">Terms & Conditions</a></li>
                            <li><a href="<?php echo base_url('project-terms'); ?>">Project Terms</a></li>
                            <li><a href="<?php echo base_url('refund-cancellation-policy'); ?>">Refund & Cancellation</a></li>
                        </ul>
                    </div>
                </div>

                <!-- Column 4: Certifications -->
                <div class="col-12 col-md-6 col-lg-2 mb-4 mb-lg-0">
                    <div class="footer-certifications">
                        <h3 class="footer-heading">Certifications</h3>
                        <ul class="footer-cert-list">
                            <li>
                                <a href="<?php echo base_url('home/certificate'); ?>" title="ISO Certification">
                                    <img src="<?php echo base_url('assets/images/is.jpeg'); ?>" alt="ISO Certification" style="max-width: 100px;">
                                </a>
                            </li>
                            <li>
                                <a href="<?php echo base_url('home/certificate'); ?>" title="Certification">
                                    <img src="<?php echo base_url('assets/images/ia.jpeg'); ?>" alt="Certification" style="max-width: 100px;">
                                </a>
                            </li>
                        </ul>
                    </div>
                </div>

                <!-- Column 5: Download App -->
                <div class="col-12 col-md-6 col-lg-2 mb-4 mb-lg-0">
                    <div class="footer-app-download">
                        <h3 class="footer-heading">Download App</h3>
                        <a href="https://play.google.com/store/apps/details?id=com.arknox.in" target="_blank" rel="noopener noreferrer" class="play-store-badge no-lightbox" title="Download Arknox App on Google Play" data-no-popup="true">
                            <img src="https://upload.wikimedia.org/wikipedia/commons/7/78/Google_Play_Store_badge_EN.svg" alt="Get it on Google Play" class="no-lightbox" data-no-popup="true" style="pointer-events: none;">
                        </a>
                        <div style="margin-top: 25px;">
                            <h3 class="footer-heading" style="font-size: 16px;">Policies</h3>
                            <ul class="footer-links-list">
                                <li><a href="<?php echo base_url('return'); ?>">Return Policy</a></li>
                                <li><a href="<?php echo base_url('shipping'); ?>">Shipping Policy</a></li>
                            </ul>
                        </div>
                    </div>
                </div>
            </div>
            <!-- row end -->
        </div>
        <!-- container end -->
    </div>

    <!-- Bottom Footer Bar -->
    <div class="footer-bottom">
        <!-- container start -->
        <div class="container">
            <!-- row start -->
            <div class="row align-items-center">
                <div class="col-md-6 text-center text-md-start mb-2 mb-md-0">
                    <p>&copy; Copyrights 2024 - <?php echo date('Y'); ?>. All rights reserved by <a href="<?php echo base_url(); ?>">Arknox Technology</a>.</p>
                </div>
                <div class="col-md-6 text-center text-md-end">
                    <p>Designed & Developed with <span style="color: #F25C05;">&#10084;</span> by <a href="<?php echo base_url(); ?>">Arknox Technology</a></p>
                </div>
            </div>
            <!-- row end -->
        </div>
        <!-- container end -->
    </div>

    <!-- load the footer menu -->
    <?php
    if (!empty($footer_code)) {
        echo $footer_code;
    }
    ?>
</footer>