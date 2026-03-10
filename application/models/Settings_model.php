<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Settings_model extends CI_Model
{
    /**
     * Get SMTP settings from the database
     * @return array SMTP settings
     */
    public function get_smtp_settings()
    {
        // Check if running on localhost and use Gmail configuration
        if ($this->is_localhost_from_base_url()) {
            return $this->get_gmail_smtp_settings();
        }

        $query = $this->db->get_where('settings', ['key' => 'smtp_settings']);
        if ($query->num_rows() > 0) {
            return json_decode($query->row()->value, true);
        } else {
            // Default settings
            return [
                'protocol' => 'smtp',
                'smtp_host' => '',
                'smtp_port' => '465',
                'smtp_user' => '',
                'smtp_pass' => '',
                'mailtype' => 'html',
                'smtp_crypto' => 'ssl',
                'charset' => 'utf-8',
                'newline' => "\r\n",
                'wordwrap' => true,
                'smtp_timeout' => 30,  // Connection timeout in seconds
                'smtp_keepalive' => false,
                'smtp_debug' => 0  // 0 = no debug, 1 = errors and messages, 2 = messages only
            ];
        }
    }

    /**
     * Get Gmail SMTP settings for localhost development
     * @return array Gmail SMTP settings
     */
    private function get_gmail_smtp_settings()
    {
        return [
            'protocol' => 'smtp',
            'smtp_host' => $_ENV['GMAIL_SMTP_HOST'] ?? 'smtp.gmail.com',
            'smtp_port' => $_ENV['GMAIL_SMTP_PORT'] ?? '587',
            'smtp_user' => $_ENV['GMAIL_SMTP_USER'] ?? '',
            'smtp_pass' => $_ENV['GMAIL_SMTP_PASS'] ?? '',
            'mailtype' => 'html',
            'smtp_crypto' => $_ENV['GMAIL_SMTP_CRYPTO'] ?? 'tls',
            'charset' => 'utf-8',
            'newline' => "\r\n",
            'wordwrap' => true,
            'smtp_timeout' => 30,
            'smtp_keepalive' => false,
            'smtp_debug' => 1  // Enable debug for development
        ];
    }

    /**
     * Update SMTP settings
     * @param array $data SMTP settings data
     * @return bool Success status
     */
    public function update_smtp_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'smtp_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'smtp_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'smtp_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get Razorpay settings from the database
     * @return array Razorpay settings
     */
    public function get_razorpay_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'razorpay_settings']);
        if ($query->num_rows() > 0) {
            $settings = json_decode($query->row()->value, true);

            // Ensure backward compatibility - if old format, convert to new format
            if (!isset($settings['test_key_id'])) {
                $settings = [
                    'live_key_id' => $settings['key_id'] ?? '',
                    'live_key_secret' => $settings['key_secret'] ?? '',
                    'test_key_id' => '',
                    'test_key_secret' => '',
                    'is_active' => $settings['is_active'] ?? false
                ];
            }

            return $settings;
        } else {
            // Default settings with both test and live keys
            return [
                'live_key_id' => '',
                'live_key_secret' => '',
                'test_key_id' => '',
                'test_key_secret' => '',
                'is_active' => false
            ];
        }
    }

    /**
     * Get active Razorpay keys based on environment (localhost = test, production = live)
     * @return array Active Razorpay keys
     */
    public function get_active_razorpay_keys()
    {
        $settings = $this->get_razorpay_settings();

        // Check if we're on localhost
        $is_localhost = $this->is_localhost_from_base_url();

        if ($is_localhost) {
            // Use test keys for localhost
            return [
                'key_id' => $settings['test_key_id'] ?? '',
                'key_secret' => $settings['test_key_secret'] ?? '',
                'is_active' => $settings['is_active'] ?? false,
                'environment' => 'test'
            ];
        } else {
            // Use live keys for production
            return [
                'key_id' => $settings['live_key_id'] ?? '',
                'key_secret' => $settings['live_key_secret'] ?? '',
                'is_active' => $settings['is_active'] ?? false,
                'environment' => 'live'
            ];
        }
    }

    /**
     * Check if current environment is localhost based on base URL
     * @return bool True if localhost, false otherwise
     */
    public function is_localhost_from_base_url()
    {
        $base_url = $this->config->item('base_url');

        if (empty($base_url)) {
            return false;
        }

        // Check for localhost patterns
        $localhost_patterns = [
            'http://localhost/',
            'http://localhost:',
            'https://localhost/',
            'https://localhost:',
            'http://127.0.0.1',
            'https://127.0.0.1'
        ];

        foreach ($localhost_patterns as $pattern) {
            if (strpos($base_url, $pattern) === 0) {
                return true;
            }
        }

        return false;
    }

    /**
     * Update Razorpay settings
     * @param array $data Razorpay settings data
     * @return bool Success status
     */
    public function update_razorpay_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'razorpay_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'razorpay_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'razorpay_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get Google OAuth settings from the database
     * @return array Google OAuth settings
     */
    public function get_google_oauth_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'google_oauth_settings']);
        if ($query->num_rows() > 0) {
            return json_decode($query->row()->value, true);
        } else {
            // Default settings
            return [
                'client_id' => '',
                'client_secret' => '',
                'is_active' => false
            ];
        }
    }

    /**
     * Update Google OAuth settings
     * @param array $data Google OAuth settings data
     * @return bool Success status
     */
    public function update_google_oauth_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'google_oauth_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'google_oauth_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'google_oauth_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get maintenance mode settings from the database
     * @return array Maintenance mode settings
     */
    public function get_maintenance_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'maintenance_settings']);
        if ($query->num_rows() > 0) {
            return json_decode($query->row()->value, true);
        } else {
            // Default settings
            return [
                'is_active' => false,
                'message' => 'Our website is currently undergoing maintenance. Please check back later.',
                'title' => 'Site Under Maintenance'
            ];
        }
    }

    /**
     * Update maintenance mode settings
     * @param array $data Maintenance mode settings data
     * @return bool Success status
     */
    public function update_maintenance_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'maintenance_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'maintenance_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'maintenance_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get payment reminder settings
     * @return array Payment reminder settings
     */
    public function get_payment_reminder_settings()
    {
        $default_settings = [
            'frequency_days' => 7,
            'last_sent' => null,
            'is_active' => true
        ];

        $query = $this->db->get_where('settings', ['key' => 'payment_reminder_settings']);

        if ($query->num_rows() > 0) {
            $settings_json = $query->row()->value;
            $settings = json_decode($settings_json, true);

            if (is_array($settings)) {
                return array_merge($default_settings, $settings);
            }
        }

        return $default_settings;
    }

    /**
     * Update payment reminder settings
     * @param array $data Payment reminder settings data
     * @return bool Success status
     */
    public function update_payment_reminder_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'payment_reminder_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'payment_reminder_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'payment_reminder_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get Turnstile settings from the database
     * @return array Turnstile settings
     */
    public function get_turnstile_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'turnstile_settings']);
        if ($query->num_rows() > 0) {
            return json_decode($query->row()->value, true);
        } else {
            // Default settings
            return [
                'testing_mode' => true,
                'production_site_key' => '',
                'production_secret_key' => '',
                'test_site_key' => '1x00000000000000000000AA',
                'test_secret_key' => '1x0000000000000000000000000000000AA',
                'theme' => 'light',
                'size' => 'normal',
                'retry' => 'auto',
                'retry_interval' => 8000,
                'refresh_expired' => 'auto',
                'timeout' => 30,
                'required' => true,
                'verify_url' => 'https://challenges.cloudflare.com/turnstile/v0/siteverify'
            ];
        }
    }

    /**
     * Update Turnstile settings
     * @param array $data Turnstile settings data
     * @return bool Success status
     */
    public function update_turnstile_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'turnstile_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'turnstile_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'turnstile_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Get social media settings from the database
     * @return array Social media settings
     */
    public function get_social_media_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'social_media_settings']);
        if ($query->num_rows() > 0) {
            return json_decode($query->row()->value, true);
        } else {
            // Default empty settings - user can add manually as needed
            return [
                'links' => []  // Empty array for manual social media links
            ];
        }
    }

    /**
     * Update social media settings
     * @param array $data Social media settings data
     * @return bool Success status
     */
    public function update_social_media_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'social_media_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'social_media_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'social_media_settings',
                'value' => $settings
            ]);
        }
    }

    /**
     * Add a new social media link
     * @param array $link_data Link data (platform, url, icon, is_active)
     * @return bool Success status
     */
    public function add_social_media_link($link_data)
    {
        $settings = $this->get_social_media_settings();

        // Generate unique ID for the link
        $link_data['id'] = uniqid();
        $link_data['created_at'] = date('Y-m-d H:i:s');

        // Add to links array
        $settings['links'][] = $link_data;

        return $this->update_social_media_settings($settings);
    }

    /**
     * Update an existing social media link
     * @param string $link_id Link ID
     * @param array $link_data Updated link data
     * @return bool Success status
     */
    public function update_social_media_link($link_id, $link_data)
    {
        $settings = $this->get_social_media_settings();

        foreach ($settings['links'] as &$link) {
            if ($link['id'] === $link_id) {
                $link = array_merge($link, $link_data);
                $link['updated_at'] = date('Y-m-d H:i:s');
                break;
            }
        }

        return $this->update_social_media_settings($settings);
    }

    /**
     * Delete a social media link
     * @param string $link_id Link ID
     * @return bool Success status
     */
    public function delete_social_media_link($link_id)
    {
        $settings = $this->get_social_media_settings();

        $settings['links'] = array_filter($settings['links'], function($link) use ($link_id) {
            return $link['id'] !== $link_id;
        });

        // Re-index array
        $settings['links'] = array_values($settings['links']);

        return $this->update_social_media_settings($settings);
    }

    /**
     * Get active social media links only
     * @return array Active social media links
     */
    public function get_active_social_media_links()
    {
        $settings = $this->get_social_media_settings();

        if (!isset($settings['links'])) {
            return [];
        }

        return array_filter($settings['links'], function($link) {
            return isset($link['is_active']) && $link['is_active'] == true;
        });
    }

    /**
     * Get Cashfree settings from the database
     * @return array Cashfree settings
     */
    public function get_cashfree_settings()
    {
        $query = $this->db->get_where('settings', ['key' => 'cashfree_settings']);
        if ($query->num_rows() > 0) {
            $settings = json_decode($query->row()->value, true);

            // Ensure all fields exist (backward compatibility)
            if (!isset($settings['test_app_id'])) {
                $settings = [
                    'live_app_id' => $settings['app_id'] ?? '',
                    'live_secret_key' => $settings['secret_key'] ?? '',
                    'test_app_id' => '',
                    'test_secret_key' => '',
                    'webhook_secret' => $settings['webhook_secret'] ?? '',
                    'is_active' => $settings['is_active'] ?? false
                ];
            }

            // Ensure webhook_secret exists even in new format
            if (!isset($settings['webhook_secret'])) {
                $settings['webhook_secret'] = '';
            }

            return $settings;
        } else {
            // Default settings with both test and live keys
            return [
                'live_app_id' => '',
                'live_secret_key' => '',
                'test_app_id' => '',
                'test_secret_key' => '',
                'webhook_secret' => '',
                'is_active' => false
            ];
        }
    }

    /**
     * Get active Cashfree keys based on environment (localhost = test, production = live)
     * @return array Active Cashfree keys
     */
    public function get_active_cashfree_keys()
    {
        $settings = $this->get_cashfree_settings();

        // Check if we're on localhost
        $is_localhost = $this->is_localhost_from_base_url();

        if ($is_localhost) {
            // Use test keys for localhost
            return [
                'app_id' => $settings['test_app_id'] ?? '',
                'secret_key' => $settings['test_secret_key'] ?? '',
                'is_active' => $settings['is_active'] ?? false,
                'environment' => 'test'
            ];
        } else {
            // Use live keys for production
            return [
                'app_id' => $settings['live_app_id'] ?? '',
                'secret_key' => $settings['live_secret_key'] ?? '',
                'is_active' => $settings['is_active'] ?? false,
                'environment' => 'live'
            ];
        }
    }

    /**
     * Update Cashfree settings
     * @param array $data Cashfree settings data
     * @return bool Success status
     */
    public function update_cashfree_settings($data)
    {
        $settings = json_encode($data);
        $this->db->where('key', 'cashfree_settings');
        $query = $this->db->get('settings');

        if ($query->num_rows() > 0) {
            $this->db->where('key', 'cashfree_settings');
            return $this->db->update('settings', ['value' => $settings]);
        } else {
            return $this->db->insert('settings', [
                'key' => 'cashfree_settings',
                'value' => $settings
            ]);
        }
    }
}
