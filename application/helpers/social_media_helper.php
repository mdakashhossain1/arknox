<?php
defined('BASEPATH') or exit('No direct script access allowed');

if (!function_exists('get_social_media_settings')) {
    /**
     * Get social media settings from database
     * @return array Social media settings
     */
    function get_social_media_settings() {
        $CI =& get_instance();
        $CI->load->model('Settings_model');
        return $CI->Settings_model->get_social_media_settings();
    }
}

if (!function_exists('render_social_media_links')) {
    /**
     * Render social media links HTML from flexible settings
     * @param array $settings Social media settings (optional)
     * @param string $class_prefix CSS class prefix for styling
     * @return string HTML for social media links
     */
    function render_social_media_links($settings = null, $class_prefix = 'social-link') {
        if ($settings === null) {
            $settings = get_social_media_settings();
        }

        $html = '';

        // Check if we have the new flexible structure
        if (isset($settings['links']) && is_array($settings['links'])) {
            foreach ($settings['links'] as $link) {
                // Only show active links
                if (!empty($link['is_active']) && !empty($link['url'])) {
                    $url = $link['url'];

                    // Special handling for phone numbers (WhatsApp)
                    if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                        $url = 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                    }

                    $icon = !empty($link['icon']) ? $link['icon'] : 'fas fa-link';
                    $platform = strtolower($link['platform']);

                    $html .= '<a href="' . htmlspecialchars($url) . '" target="_blank" ';
                    $html .= 'class="' . $class_prefix . ' ' . $platform . '" ';
                    $html .= 'title="' . htmlspecialchars($link['platform']) . '">';
                    $html .= '<i class="' . $icon . '"></i>';
                    $html .= '</a>';
                }
            }
        }

        return $html;
    }
}

if (!function_exists('get_social_media_link')) {
    /**
     * Get a specific social media link by platform name
     * @param string $platform Platform name (facebook, twitter, instagram, etc.)
     * @param array $settings Social media settings (optional)
     * @return string|null URL for the platform or null if not available
     */
    function get_social_media_link($platform, $settings = null) {
        if ($settings === null) {
            $settings = get_social_media_settings();
        }

        // Check if we have the new flexible structure
        if (isset($settings['links']) && is_array($settings['links'])) {
            $platform_lower = strtolower($platform);

            foreach ($settings['links'] as $link) {
                if (strtolower($link['platform']) === $platform_lower && !empty($link['is_active']) && !empty($link['url'])) {
                    $url = $link['url'];

                    // Special handling for phone numbers (WhatsApp)
                    if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                        return 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                    }

                    return $url;
                }
            }
        }

        return null;
    }
}

if (!function_exists('get_active_social_media_links')) {
    /**
     * Get all active social media links
     * @param array $settings Social media settings (optional)
     * @return array Active social media links
     */
    function get_active_social_media_links($settings = null) {
        if ($settings === null) {
            $settings = get_social_media_settings();
        }

        $active_links = [];

        if (isset($settings['links']) && is_array($settings['links'])) {
            foreach ($settings['links'] as $link) {
                if (!empty($link['is_active']) && !empty($link['url'])) {
                    $active_links[] = $link;
                }
            }
        }

        return $active_links;
    }
}

if (!function_exists('render_email_social_media_links')) {
    /**
     * Render social media links for email templates
     * @param array $settings Social media settings (optional)
     * @param string $style Email-specific styling (default, rounded-black, etc.)
     * @return string HTML for email social media links
     */
    function render_email_social_media_links($settings = null, $style = 'rounded-black') {
        if ($settings === null) {
            $settings = get_social_media_settings();
        }

        $html = '';

        // Check if we have the new flexible structure
        if (isset($settings['links']) && is_array($settings['links'])) {
            foreach ($settings['links'] as $link) {
                // Only show active links
                if (!empty($link['is_active']) && !empty($link['url'])) {
                    $url = $link['url'];
                    $platform = strtolower($link['platform']);

                    // Special handling for phone numbers (WhatsApp)
                    if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                        $url = 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                        $platform = 'whatsapp';
                    }

                    // Map platform names to email icon URLs
                    $icon_map = [
                        'facebook' => 'facebook-rounded-black.png',
                        'twitter' => 'x-rounded-black.png',
                        'x' => 'x-rounded-black.png',
                        'instagram' => 'instagram-rounded-black.png',
                        'linkedin' => 'linkedin-rounded-black.png',
                        'youtube' => 'youtube-rounded-black.png',
                        'whatsapp' => 'whatsapp-rounded-black.png',
                        'telegram' => 'telegram-rounded-black.png',
                        'github' => 'github-rounded-black.png',
                        'pinterest' => 'pinterest-rounded-black.png',
                        'tiktok' => 'tiktok-rounded-black.png'
                    ];

                    $icon_filename = isset($icon_map[$platform]) ? $icon_map[$platform] : 'link-rounded-black.png';
                    $icon_url = "https://elonvow.stripocdn.email/content/assets/img/social-icons/{$style}/{$icon_filename}";

                    $html .= '<a href="' . htmlspecialchars($url) . '" target="_blank" style="display: inline-block; margin: 0 10px; text-decoration: none;">';
                    $html .= '<img src="' . $icon_url . '" alt="' . htmlspecialchars($link['platform']) . '" width="24" height="24" style="display: block; border: 0; outline: none; text-decoration: none;">';
                    $html .= '</a>';
                }
            }
        }

        // Fallback to default ArKnox social media if no custom links
        if (empty($html)) {
            $html .= '<a href="https://www.facebook.com/people/Arknox-Technology/61567105649997/" target="_blank" style="display: inline-block; margin: 0 10px; text-decoration: none;">';
            $html .= '<img src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/facebook-rounded-black.png" alt="Facebook" width="24" height="24" style="display: block; border: 0; outline: none; text-decoration: none;">';
            $html .= '</a>';

            $html .= '<a href="https://x.com/arknoxindia?t=KA4dahA15TPnZYbKww0-_w&s=09" target="_blank" style="display: inline-block; margin: 0 10px; text-decoration: none;">';
            $html .= '<img src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/x-rounded-black.png" alt="Twitter" width="24" height="24" style="display: block; border: 0; outline: none; text-decoration: none;">';
            $html .= '</a>';
        }

        return $html;
    }
}

if (!function_exists('render_email_social_media_table')) {
    /**
     * Render social media links as table cells for email templates
     * @param array $settings Social media settings (optional)
     * @param string $style Email-specific styling
     * @param bool $wrap_in_row Whether to wrap the cells in a table row (default: false)
     * @return string HTML table cells for email social media links
     */
    function render_email_social_media_table($settings = null, $style = 'rounded-black', $wrap_in_row = false) {
        if ($settings === null) {
            $settings = get_social_media_settings();
        }

        $html = '';

        // Check if we have the new flexible structure
        if (isset($settings['links']) && is_array($settings['links'])) {
            foreach ($settings['links'] as $link) {
                // Only show active links
                if (!empty($link['is_active']) && !empty($link['url'])) {
                    $url = $link['url'];
                    $platform = strtolower($link['platform']);

                    // Special handling for phone numbers (WhatsApp)
                    if (preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
                        $url = 'https://wa.me/' . preg_replace('/[^0-9+]/', '', $url);
                        $platform = 'whatsapp';
                    }

                    // Map platform names to email icon URLs
                    $icon_map = [
                        'facebook' => 'facebook-rounded-black.png',
                        'twitter' => 'x-rounded-black.png',
                        'x' => 'x-rounded-black.png',
                        'instagram' => 'instagram-rounded-black.png',
                        'linkedin' => 'linkedin-rounded-black.png',
                        'youtube' => 'youtube-rounded-black.png',
                        'whatsapp' => 'whatsapp-rounded-black.png',
                        'telegram' => 'telegram-rounded-black.png',
                        'github' => 'github-rounded-black.png',
                        'pinterest' => 'pinterest-rounded-black.png',
                        'tiktok' => 'tiktok-rounded-black.png'
                    ];

                    $icon_filename = isset($icon_map[$platform]) ? $icon_map[$platform] : 'link-rounded-black.png';
                    $icon_url = "https://elonvow.stripocdn.email/content/assets/img/social-icons/{$style}/{$icon_filename}";

                    $html .= '<td align="center" valign="top" style="padding:0;Margin:0;padding-right:25px">';
                    $html .= '<a target="_blank" href="' . htmlspecialchars($url) . '" style="-webkit-text-size-adjust:none;-ms-text-size-adjust:none;mso-line-height-rule:exactly;text-decoration:underline;color:#563993;font-size:14px">';
                    $html .= '<img title="' . htmlspecialchars($link['platform']) . '" src="' . $icon_url . '" alt="' . htmlspecialchars($link['platform']) . '" height="24" width="24" style="display:block;border:0;outline:none;text-decoration:none;-ms-interpolation-mode:bicubic">';
                    $html .= '</a></td>';
                }
            }
        }

        // Fallback to default ArKnox social media if no custom links
        if (empty($html)) {
            $html .= '<td align="center" valign="top" style="padding:0;Margin:0;padding-right:25px">';
            $html .= '<a target="_blank" href="https://www.facebook.com/people/Arknox-Technology/61567105649997/" style="-webkit-text-size-adjust:none;-ms-text-size-adjust:none;mso-line-height-rule:exactly;text-decoration:underline;color:#563993;font-size:14px">';
            $html .= '<img title="Facebook" src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/facebook-rounded-black.png" alt="Facebook" height="24" width="24" style="display:block;border:0;outline:none;text-decoration:none;-ms-interpolation-mode:bicubic">';
            $html .= '</a></td>';

            $html .= '<td align="center" valign="top" style="padding:0;Margin:0;padding-right:25px">';
            $html .= '<a target="_blank" href="https://x.com/arknoxindia?t=KA4dahA15TPnZYbKww0-_w&s=09" style="-webkit-text-size-adjust:none;-ms-text-size-adjust:none;mso-line-height-rule:exactly;text-decoration:underline;color:#563993;font-size:14px">';
            $html .= '<img title="Twitter" src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/x-rounded-black.png" alt="Twitter" height="24" width="24" style="display:block;border:0;outline:none;text-decoration:none;-ms-interpolation-mode:bicubic">';
            $html .= '</a></td>';

            $html .= '<td align="center" valign="top" style="padding:0;Margin:0;padding-right:25px">';
            $html .= '<a target="_blank" href="https://www.instagram.com/arknoxtech/" style="-webkit-text-size-adjust:none;-ms-text-size-adjust:none;mso-line-height-rule:exactly;text-decoration:underline;color:#563993;font-size:14px">';
            $html .= '<img title="Instagram" src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/instagram-rounded-black.png" alt="Instagram" height="24" width="24" style="display:block;border:0;outline:none;text-decoration:none;-ms-interpolation-mode:bicubic">';
            $html .= '</a></td>';

            $html .= '<td align="center" valign="top" style="padding:0;Margin:0">';
            $html .= '<a target="_blank" href="https://youtube.com/@arknoxtechnology" style="-webkit-text-size-adjust:none;-ms-text-size-adjust:none;mso-line-height-rule:exactly;text-decoration:underline;color:#563993;font-size:14px">';
            $html .= '<img title="YouTube" src="https://elonvow.stripocdn.email/content/assets/img/social-icons/rounded-black/youtube-rounded-black.png" alt="YouTube" height="24" width="24" style="display:block;border:0;outline:none;text-decoration:none;-ms-interpolation-mode:bicubic">';
            $html .= '</a></td>';
        }

        // Wrap in table row if requested
        if ($wrap_in_row && !empty($html)) {
            $html = '<tr>' . $html . '</tr>';
        }

        return $html;
    }
}
?>
