<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?php echo isset($title) ? $title : 'Site Under Maintenance'; ?></title>
    <link href="<?php echo base_url('assets/css/bootstrap.min.css') ?>" rel="stylesheet">
    <link rel="stylesheet" href="<?php echo base_url('assets/css/styles.css'); ?>">
    <link href="<?php echo base_url('assets/admin/vendor/fontawesome-free/css/all.min.css'); ?>" rel="stylesheet">
    <link rel="shortcut icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
    <link rel="icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
    <link rel="apple-touch-icon" sizes="57x57"
        href="<?php echo base_url('assets/images/favicon/apple-icon-57x57.png'); ?>">
    <link rel="apple-touch-icon" sizes="60x60"
        href="<?php echo base_url('assets/images/favicon/apple-icon-60x60.png'); ?>">
    <link rel="apple-touch-icon" sizes="72x72"
        href="<?php echo base_url('assets/images/favicon/apple-icon-72x72.png'); ?>">
    <link rel="apple-touch-icon" sizes="76x76"
        href="<?php echo base_url('assets/images/favicon/apple-icon-76x76.png'); ?>">
    <link rel="apple-touch-icon" sizes="114x114"
        href="<?php echo base_url('assets/images/favicon/apple-icon-114x114.png'); ?>">
    <link rel="apple-touch-icon" sizes="120x120"
        href="<?php echo base_url('assets/images/favicon/apple-icon-120x120.png'); ?>">
    <link rel="apple-touch-icon" sizes="144x144"
        href="<?php echo base_url('assets/images/favicon/apple-icon-144x144.png'); ?>">
    <link rel="apple-touch-icon" sizes="152x152"
        href="<?php echo base_url('assets/images/favicon/apple-icon-152x152.png'); ?>">
    <link rel="apple-touch-icon" sizes="180x180"
        href="<?php echo base_url('assets/images/favicon/apple-icon-180x180.png'); ?>">
    <link rel="icon" type="image/png" sizes="192x192"
        href="<?php echo base_url('assets/images/favicon/android-icon-192x192.png'); ?>">
    <link rel="icon" type="image/png" sizes="32x32"
        href="<?php echo base_url('assets/images/favicon/favicon-32x32.png'); ?>">
    <link rel="icon" type="image/png" sizes="96x96"
        href="<?php echo base_url('assets/images/favicon/favicon-96x96.png'); ?>">
    <link rel="icon" type="image/png" sizes="16x16"
        href="<?php echo base_url('assets/images/favicon/favicon-16x16.png'); ?>">
    <link rel="manifest" href="<?php echo base_url('assets/images/favicon/manifest.json'); ?>">
    <meta name="msapplication-config" content="<?php echo base_url('assets/images/favicon/browserconfig.xml'); ?>">
    <meta name="msapplication-TileColor" content="#F25C05">
    <meta name="msapplication-TileImage" content="<?php echo base_url('assets/images/favicon/ms-icon-144x144.png'); ?>">
    <meta name="theme-color" content="#F25C05">
    <style>
        body {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
        }

        .maintenance-container {
            background: rgba(255, 255, 255, 0.95);
            border-radius: 20px;
            padding: 3rem;
            box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1);
            text-align: center;
            max-width: 600px;
            margin: 2rem;
        }

        .maintenance-icon {
            font-size: 4rem;
            color: #ff6b35;
            margin-bottom: 1.5rem;
            animation: pulse 2s infinite;
        }

        @keyframes pulse {
            0% {
                transform: scale(1);
            }

            50% {
                transform: scale(1.1);
            }

            100% {
                transform: scale(1);
            }
        }

        .maintenance-title {
            color: #333;
            font-size: 2.5rem;
            font-weight: 700;
            margin-bottom: 1rem;
        }

        .maintenance-message {
            color: #666;
            font-size: 1.2rem;
            line-height: 1.6;
            margin-bottom: 2rem;
        }

        .progress-container {
            margin: 2rem 0;
        }

        .progress {
            height: 8px;
            border-radius: 10px;
            background-color: #e9ecef;
        }

        .progress-bar {
            background: linear-gradient(90deg, #ff6b35, #f7931e);
            border-radius: 10px;
            animation: loading 3s ease-in-out infinite;
        }

        @keyframes loading {
            0% {
                width: 0%;
            }

            50% {
                width: 70%;
            }

            100% {
                width: 100%;
            }
        }

        .contact-info {
            margin-top: 2rem;
            padding-top: 2rem;
            border-top: 1px solid #eee;
        }

        .contact-info p {
            color: #888;
            margin-bottom: 0.5rem;
        }

        .social-links {
            margin-top: 1rem;
        }

        .social-links a {
            color: #667eea;
            font-size: 1.5rem;
            margin: 0 0.5rem;
            transition: color 0.3s ease;
        }

        .social-links a:hover {
            color: #ff6b35;
        }
    </style>
</head>

<body>
    <div class="maintenance-container">
        <div class="maintenance-icon">
            <i class="fas fa-tools"></i>
        </div>
        <h1 class="maintenance-title">
            <?php echo isset($title) ? htmlspecialchars($title) : 'Site Under Maintenance'; ?>
        </h1>
        <p class="maintenance-message">
            <?php echo isset($message) ? htmlspecialchars($message) : 'Our website is currently undergoing maintenance. Please check back later.'; ?>
        </p>

        <div class="progress-container">
            <div class="progress">
                <div class="progress-bar" role="progressbar"></div>
            </div>
            <small class="text-muted mt-2 d-block">We're working hard to improve your experience</small>
        </div>

        <div class="contact-info">
            <p><strong>Need immediate assistance?</strong></p>
            <p>Contact us at: <a href="mailto:arknoxindia@gmail.com">arknoxindia@gmail.com</a></p>

            <div class="social-links">
                <?php
                // Load social media helper and get dynamic links
                $CI =& get_instance();
                $CI->load->helper('social_media');
                $active_links = get_active_social_media_links();

                if (!empty($active_links)) {
                    foreach ($active_links as $link) {
                        $url = $link['url'];
                        // Special handling for phone numbers (WhatsApp)
                        if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                            $url = 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                        }
                        $icon = !empty($link['icon']) ? $link['icon'] : 'fas fa-link';
                        echo '<a href="' . htmlspecialchars($url) . '" target="_blank" title="' . htmlspecialchars($link['platform']) . '"><i class="' . htmlspecialchars($icon) . '"></i></a>';
                    }
                } else {
                    // Fallback to default links
                    echo '<a href="https://www.facebook.com/people/Arknox-Technology/61567105649997/" target="_blank" title="Facebook"><i class="fab fa-facebook"></i></a>';
                    echo '<a href="https://x.com/arknoxindia?t=KA4dahA15TPnZYbKww0-_w&s=09" target="_blank" title="Twitter"><i class="fab fa-twitter"></i></a>';
                    echo '<a href="https://www.instagram.com/arknoxindia/" target="_blank" title="Instagram"><i class="fab fa-instagram"></i></a>';
                }
                ?>
            </div>
        </div>
    </div>

    <!-- Load Footer -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
</body>

</html>