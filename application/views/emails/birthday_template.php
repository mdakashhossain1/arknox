<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Happy Birthday!</title>
    <style>
        @keyframes float {
            0% { transform: translateY(0px); }
            50% { transform: translateY(-5px); }
            100% { transform: translateY(0px); }
        }

        body {
            font-family: Arial, sans-serif;
            background-color: #f8f9fc;
            margin: 0;
            padding: 0;
        }

        .container {
            max-width: 600px;
            margin: 0 auto;
            padding: 0;
            background: linear-gradient(135deg, #ffffff 0%, #f8f9fc 100%);
            border-radius: 15px;
            box-shadow: 0 6px 20px rgba(0,0,0,0.08);
            overflow: hidden;
        }

        .header {
            text-align: center;
            padding: 30px 20px;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            border-radius: 15px 15px 0 0;
            position: relative;
            overflow: hidden;
        }

        .header::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><pattern id="grain" width="100" height="100" patternUnits="userSpaceOnUse"><circle cx="25" cy="25" r="1" fill="rgba(255,255,255,0.1)"/><circle cx="75" cy="75" r="1" fill="rgba(255,255,255,0.1)"/></pattern></defs><rect width="100" height="100" fill="url(%23grain)"/></svg>');
            opacity: 0.1;
        }

        .header h1 {
            color: white;
            font-weight: bold;
            font-size: 32px;
            margin: 0;
            position: relative;
            z-index: 1;
            text-shadow: 0 2px 4px rgba(0,0,0,0.1);
        }

        @keyframes rainbow-text {
            0% { background-position: 0% 50%; }
            50% { background-position: 100% 50%; }
            100% { background-position: 0% 50%; }
        }

        .content {
            padding: 20px 30px;
            text-align: center;
            position: relative;
        }

        .birthday-card {
            display: flex;
            align-items: center;
            background-color: #ffffff;
            border-radius: 12px;
            padding: 15px;
            margin-bottom: 25px;
            box-shadow: 0 4px 10px rgba(0,0,0,0.05);
            position: relative;
        }

        .image-container {
            position: relative;
            margin-right: 15px;
            animation: float 3s ease-in-out infinite;
        }

        .sparkle {
            position: absolute;
            width: 10px;
            height: 10px;
            border-radius: 50%;
            z-index: 2;
        }

        .sparkle:nth-child(1) {
            top: -5px;
            left: -5px;
            background-color: #ff6b6b;
            animation: sparkle 2s infinite;
        }

        .sparkle:nth-child(2) {
            top: -5px;
            right: -5px;
            background-color: #ffcc5c;
            animation: sparkle 2s infinite 0.4s;
        }

        .sparkle:nth-child(3) {
            bottom: -5px;
            left: -5px;
            background-color: #88d8b0;
            animation: sparkle 2s infinite 0.8s;
        }

        .sparkle:nth-child(4) {
            bottom: -5px;
            right: -5px;
            background-color: #4e73df;
            animation: sparkle 2s infinite 1.2s;
        }

        @keyframes sparkle {
            0% { opacity: 0.2; transform: scale(1); }
            50% { opacity: 1; transform: scale(1.2); }
            100% { opacity: 0.2; transform: scale(1); }
        }

        .gif-container {
            width: 100px;
            height: 100px;
            overflow: hidden;
            border-radius: 12px;
            box-shadow: 0 4px 8px rgba(0,0,0,0.1);
        }

        .gif-container img {
            width: 100%;
            height: 100%;
            object-fit: cover;
        }

        .birthday-message {
            flex: 1;
            text-align: left;
        }

        .birthday-title {
            font-size: 18px;
            font-weight: bold;
            color: #ff6b6b;
            margin-bottom: 5px;
        }

        .birthday-subtitle {
            font-size: 14px;
            color: #5a5c69;
        }

        .message {
            font-size: 16px;
            line-height: 1.6;
            color: #444;
            margin-bottom: 15px;
            text-align: left;
        }

        .special {
            font-size: 20px;
            font-weight: bold;
            background: linear-gradient(90deg, #ff6b6b, #ffcc5c, #88d8b0, #4e73df);
            -webkit-background-clip: text;
            background-clip: text;
            color: transparent;
            margin: 25px 0;
            padding: 10px;
            border-radius: 8px;
            background-color: rgba(255,255,255,0.8);
            box-shadow: 0 4px 8px rgba(0,0,0,0.05);
        }

        .confetti-container {
            position: absolute;
            top: 0;
            left: 0;
            width: 100%;
            height: 100%;
            pointer-events: none;
            z-index: 0;
        }

        .confetti {
            position: absolute;
            width: 6px;
            height: 6px;
            border-radius: 50%;
            animation: confetti-fall 3s infinite linear;
        }

        @keyframes confetti-fall {
            0% { transform: translateY(0) rotate(0deg); opacity: 1; }
            100% { transform: translateY(20px) rotate(90deg); opacity: 0; }
        }

        .confetti:nth-child(1) { left: 10%; top: 5%; background-color: #ff6b6b; animation-delay: 0s; }
        .confetti:nth-child(2) { left: 20%; top: 8%; background-color: #ffcc5c; animation-delay: 0.3s; }
        .confetti:nth-child(3) { left: 30%; top: 3%; background-color: #88d8b0; animation-delay: 0.6s; }
        .confetti:nth-child(4) { left: 40%; top: 7%; background-color: #4e73df; animation-delay: 0.9s; }
        .confetti:nth-child(5) { left: 50%; top: 2%; background-color: #ff6b6b; animation-delay: 1.2s; }
        .confetti:nth-child(6) { left: 60%; top: 9%; background-color: #ffcc5c; animation-delay: 1.5s; }
        .confetti:nth-child(7) { left: 70%; top: 4%; background-color: #88d8b0; animation-delay: 1.8s; }
        .confetti:nth-child(8) { left: 80%; top: 6%; background-color: #4e73df; animation-delay: 2.1s; }
        .confetti:nth-child(9) { left: 90%; top: 1%; background-color: #ff6b6b; animation-delay: 2.4s; }

        .footer {
            text-align: center;
            padding: 20px 0;
            color: #888;
            font-size: 12px;
            border-top: 1px solid #eee;
            background-color: #f8f9fc;
        }

        .social-links {
            margin: 15px 0;
        }

        .social-links a {
            display: inline-block;
            margin: 0 10px;
            text-decoration: none;
        }

        .social-links img {
            width: 24px;
            height: 24px;
        }

        .cta-button {
            display: inline-block;
            padding: 15px 30px;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            text-decoration: none;
            border-radius: 30px;
            font-weight: bold;
            margin: 20px 0;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            transition: all 0.3s ease;
        }

        .cta-button:hover {
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🎉 Happy Birthday, <?php echo $first_name; ?>! 🎉</h1>
        </div>

        <div class="content">
            <div class="confetti-container">
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
                <div class="confetti"></div>
            </div>

            <div class="birthday-card">
                <div class="image-container">
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <div class="gif-container">
                        <img src="<?php echo $gif_url; ?>" alt="Birthday Celebration">
                    </div>
                </div>

                <div class="birthday-message">
                    <div class="birthday-title">
                        It's Your Special Day!
                    </div>
                    <div class="birthday-subtitle">
                        Wishing you an amazing <?php echo $age . $age_suffix; ?> birthday!
                    </div>
                </div>
            </div>

            <p class="message">
                Dear <?php echo $first_name . ' ' . $last_name; ?>,
            </p>

            <p class="message">
                On this special day, we want to wish you the happiest of birthdays!
                May your day be filled with joy, laughter, and wonderful memories.
            </p>

            <p class="special">
                May all your dreams and wishes come true!
            </p>

            <p class="message">
                Thank you for being a valued member of our community. We appreciate your
                continued support and trust in Arknox Technology.
            </p>

            <a href="https://arknox.in" class="cta-button">Visit Our Website</a>

            <p class="message">
                Best wishes,<br>
                The Arknox Technology Team
            </p>

            <div class="social-links">
                <?php
                // Load social media helper and get dynamic links
                $CI =& get_instance();
                $CI->load->helper('social_media');
                echo render_email_social_media_links();
                ?>
            </div>
        </div>

        <div class="footer">
            <p>This is an automated message. Please do not reply to this email.</p>
            <p>&copy; <?php echo date('Y'); ?> Arknox Technology. All rights reserved.</p>
        </div>
    </div>
</body>
</html>
