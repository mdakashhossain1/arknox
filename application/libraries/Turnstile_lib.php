<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Cloudflare Turnstile Library
 * 
 * This library provides methods to verify Turnstile tokens with Cloudflare's API
 */
class Turnstile_lib {

    protected $CI;
    protected $settings;
    protected $secret_key;
    protected $verify_url;
    protected $timeout;
    protected $testing_mode;

    public function __construct() {
        $this->CI =& get_instance();
        $this->CI->load->model('Settings_model');

        // Get settings from database
        $this->settings = $this->CI->Settings_model->get_turnstile_settings();

        // Check if running on localhost by examining base_url
        $this->CI->load->config('config');
        $base_url = $this->CI->config->item('base_url');
        $is_localhost = $this->is_localhost_from_base_url($base_url);
        $database_testing_mode = $this->settings['testing_mode'] ?? false;

        // If it's clearly a production domain (has a proper TLD), respect database setting
        $server_name = $_SERVER['SERVER_NAME'] ?? $_SERVER['HTTP_HOST'] ?? '';
        $is_production_domain = preg_match('/\.(com|org|net|in|co|io|dev|app|xyz|info|biz)$/i', $server_name);

        if ($is_production_domain && !$is_localhost) {
            // For production domains, only use database setting
            $this->testing_mode = $database_testing_mode;
        } else {
            // For localhost or unclear domains, use auto-detection
            $this->testing_mode = $is_localhost || $database_testing_mode;
        }

        // Set keys based on mode
        if ($this->testing_mode) {
            $this->secret_key = $this->settings['test_secret_key'];
        } else {
            $this->secret_key = $this->settings['production_secret_key'];
        }

        $this->verify_url = $this->settings['verify_url'] ?? 'https://challenges.cloudflare.com/turnstile/v0/siteverify';
        $this->timeout = $this->settings['timeout'] ?? 30;
    }

    /**
     * Verify Turnstile token with Cloudflare API
     *
     * @param string $token The Turnstile token to verify
     * @param string $remote_ip Optional: The user's IP address
     * @return array Verification result with success status and details
     */
    public function verify($token, $remote_ip = null) {
        // Validate input
        if (empty($token)) {
            return [
                'success' => false,
                'error' => 'missing-input-response',
                'message' => 'Turnstile token is required'
            ];
        }

        // Get user's IP if not provided
        if ($remote_ip === null) {
            $remote_ip = $this->CI->input->ip_address();
        }

        // Handle testing mode
        if ($this->testing_mode) {
            return $this->handle_testing_mode($token, $remote_ip);
        }

        // Production mode verification
        if (empty($this->secret_key)) {
            log_message('error', 'Turnstile secret key not configured');
            return [
                'success' => false,
                'error' => 'configuration-error',
                'message' => 'Turnstile not properly configured'
            ];
        }

        // Get user's IP if not provided
        if ($remote_ip === null) {
            $remote_ip = $this->CI->input->ip_address();
        }

        // Prepare POST data
        $post_data = [
            'secret' => $this->secret_key,
            'response' => $token,
            'remoteip' => $remote_ip
        ];

        // Make API request
        $response = $this->make_request($post_data);

        if ($response === false) {
            return [
                'success' => false,
                'error' => 'network-error',
                'message' => 'Failed to connect to Turnstile verification service'
            ];
        }

        // Parse response
        $result = json_decode($response, true);

        if (json_last_error() !== JSON_ERROR_NONE) {
            log_message('error', 'Turnstile API returned invalid JSON: ' . $response);
            return [
                'success' => false,
                'error' => 'invalid-response',
                'message' => 'Invalid response from verification service'
            ];
        }

        // Log verification attempt
        $this->log_verification($token, $remote_ip, $result);

        return $this->format_response($result);
    }

    /**
     * Make HTTP request to Turnstile API
     * 
     * @param array $post_data Data to send in POST request
     * @return string|false Response body or false on failure
     */
    private function make_request($post_data) {
        // Try cURL first
        if (function_exists('curl_init')) {
            return $this->curl_request($post_data);
        }

        // Fallback to file_get_contents
        if (ini_get('allow_url_fopen')) {
            return $this->file_get_contents_request($post_data);
        }

        log_message('error', 'No HTTP method available for Turnstile verification');
        return false;
    }

    /**
     * Make request using cURL
     */
    private function curl_request($post_data) {
        $ch = curl_init();
        
        curl_setopt_array($ch, [
            CURLOPT_URL => $this->verify_url,
            CURLOPT_POST => true,
            CURLOPT_POSTFIELDS => http_build_query($post_data),
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT => $this->timeout,
            CURLOPT_USERAGENT => 'CodeIgniter-Turnstile/1.0',
            CURLOPT_HTTPHEADER => [
                'Content-Type: application/x-www-form-urlencoded'
            ],
            CURLOPT_SSL_VERIFYPEER => true,
            CURLOPT_SSL_VERIFYHOST => 2
        ]);

        $response = curl_exec($ch);
        $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $error = curl_error($ch);
        curl_close($ch);

        if ($response === false || !empty($error)) {
            log_message('error', 'Turnstile cURL error: ' . $error);
            return false;
        }

        if ($http_code !== 200) {
            log_message('error', 'Turnstile API returned HTTP ' . $http_code);
            return false;
        }

        return $response;
    }

    /**
     * Make request using file_get_contents
     */
    private function file_get_contents_request($post_data) {
        $context = stream_context_create([
            'http' => [
                'method' => 'POST',
                'header' => 'Content-Type: application/x-www-form-urlencoded',
                'content' => http_build_query($post_data),
                'timeout' => $this->timeout
            ]
        ]);

        $response = @file_get_contents($this->verify_url, false, $context);
        
        if ($response === false) {
            log_message('error', 'Turnstile file_get_contents request failed');
            return false;
        }

        return $response;
    }

    /**
     * Format API response for consistent return format
     */
    private function format_response($result) {
        if (!isset($result['success'])) {
            return [
                'success' => false,
                'error' => 'invalid-response',
                'message' => 'Malformed response from verification service'
            ];
        }

        if ($result['success']) {
            return [
                'success' => true,
                'challenge_ts' => $result['challenge_ts'] ?? null,
                'hostname' => $result['hostname'] ?? null,
                'action' => $result['action'] ?? null,
                'cdata' => $result['cdata'] ?? null
            ];
        }

        // Handle error codes
        $error_codes = $result['error-codes'] ?? [];
        $error_message = $this->get_error_message($error_codes);

        return [
            'success' => false,
            'error' => implode(', ', $error_codes),
            'message' => $error_message
        ];
    }

    /**
     * Get user-friendly error message from error codes
     */
    private function get_error_message($error_codes) {
        $messages = [
            'missing-input-secret' => 'The secret parameter is missing',
            'invalid-input-secret' => 'The secret parameter is invalid or malformed',
            'missing-input-response' => 'The response parameter is missing',
            'invalid-input-response' => 'The response parameter is invalid or malformed',
            'bad-request' => 'The request is invalid or malformed',
            'timeout-or-duplicate' => 'The response is no longer valid: either is too old or has been used previously',
            'internal-error' => 'An internal error happened while validating the response'
        ];

        $user_messages = [];
        foreach ($error_codes as $code) {
            if (isset($messages[$code])) {
                $user_messages[] = $messages[$code];
            } else {
                $user_messages[] = 'Unknown error: ' . $code;
            }
        }

        return empty($user_messages) ? 'Verification failed' : implode('. ', $user_messages);
    }

    /**
     * Log verification attempt for security monitoring
     */
    private function log_verification($token, $remote_ip, $result) {
        $success = $result['success'] ?? false;
        $error_codes = isset($result['error-codes']) ? implode(', ', $result['error-codes']) : '';
        
        $log_message = sprintf(
            'Turnstile verification: IP=%s, Success=%s, Errors=%s',
            $remote_ip,
            $success ? 'true' : 'false',
            $error_codes
        );

        log_message('info', $log_message);
    }

    /**
     * Check if Turnstile is required based on configuration
     */
    public function is_required() {
        return $this->settings['required'] ?? true;
    }

    /**
     * Get site key for frontend use
     */
    public function get_site_key() {
        // Use the same logic as constructor for consistency
        if ($this->testing_mode) {
            return $this->settings['test_site_key'];
        } else {
            return $this->settings['production_site_key'];
        }
    }

    /**
     * Get theme setting
     */
    public function get_theme() {
        return $this->settings['theme'] ?? 'light';
    }

    /**
     * Get size setting
     */
    public function get_size() {
        return $this->settings['size'] ?? 'normal';
    }

    /**
     * Handle testing mode verification
     *
     * @param string $token The Turnstile token to verify
     * @param string $remote_ip The user's IP address
     * @return array Verification result
     */
    private function handle_testing_mode($token, $remote_ip) {
        // Log testing mode verification
        log_message('info', 'Turnstile testing mode: Token verification for IP ' . $remote_ip);

        // In testing mode, always return success for valid test tokens
        // This simulates the Cloudflare test keys behavior
        $result = [
            'success' => true,
            'challenge_ts' => date('c'), // Current timestamp in ISO 8601 format
            'hostname' => $_SERVER['HTTP_HOST'] ?? 'localhost',
            'action' => 'login',
            'cdata' => null
        ];

        // Log the testing verification
        $this->log_verification($token, $remote_ip, $result);

        return [
            'success' => true,
            'challenge_ts' => $result['challenge_ts'],
            'hostname' => $result['hostname'],
            'action' => $result['action'],
            'cdata' => $result['cdata']
        ];
    }

    /**
     * Check if currently in testing mode
     */
    public function is_testing_mode() {
        return $this->testing_mode;
    }

    /**
     * Get current mode as string
     */
    public function get_mode() {
        return $this->testing_mode ? 'testing' : 'production';
    }

    /**
     * Check if the application is running on localhost based on base_url
     * @param string $base_url The base URL from config
     * @return bool True if running on localhost, false otherwise
     */
    private function is_localhost_from_base_url($base_url) {
        // Check if base_url starts with http://localhost/
        if (stripos($base_url, 'http://localhost/') === 0) {
            return true;
        }

        // Check for other localhost variations
        $localhost_patterns = [
            'http://localhost:',
            'https://localhost/',
            'https://localhost:',
            'http://127.0.0.1',
            'https://127.0.0.1'
        ];

        foreach ($localhost_patterns as $pattern) {
            if (stripos($base_url, $pattern) === 0) {
                return true;
            }
        }

        return false;
    }

    /**
     * Check if the application is running on localhost
     * @return bool True if running on localhost, false otherwise
     */
    private function is_localhost() {
        // Get the server name/host
        $server_name = $_SERVER['SERVER_NAME'] ?? $_SERVER['HTTP_HOST'] ?? '';
        $server_addr = $_SERVER['SERVER_ADDR'] ?? '';
        $remote_addr = $_SERVER['REMOTE_ADDR'] ?? '';

        // Common localhost indicators
        $localhost_names = [
            'localhost',
            '127.0.0.1',
            '::1',
            'local',
            'dev',
            'development'
        ];

        // Check server name
        foreach ($localhost_names as $localhost) {
            if (stripos($server_name, $localhost) !== false) {
                return true;
            }
        }

        // Check if server address is localhost
        if (in_array($server_addr, ['127.0.0.1', '::1'])) {
            return true;
        }

        // Check if remote address is localhost (for CLI or local requests)
        if (in_array($remote_addr, ['127.0.0.1', '::1'])) {
            return true;
        }

        // Check for common development domains
        if (preg_match('/\.(local|dev|test)$/i', $server_name)) {
            return true;
        }

        // Check for IP addresses in private ranges (common for local development)
        if (filter_var($server_name, FILTER_VALIDATE_IP)) {
            if (filter_var($server_name, FILTER_VALIDATE_IP, FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE) === false) {
                return true;
            }
        }

        return false;
    }

    /**
     * Debug method to check current Turnstile configuration
     * Only works in development environment
     */
    public function debug_config() {
        if (ENVIRONMENT !== 'development') {
            return ['error' => 'Debug only available in development environment'];
        }

        $server_name = $_SERVER['SERVER_NAME'] ?? $_SERVER['HTTP_HOST'] ?? '';
        $is_localhost = $this->is_localhost();
        $is_production_domain = preg_match('/\.(com|org|net|in|co|io|dev|app|xyz|info|biz)$/i', $server_name);

        return [
            'server_name' => $server_name,
            'is_localhost' => $is_localhost,
            'is_production_domain' => $is_production_domain,
            'database_testing_mode' => $this->settings['testing_mode'] ?? false,
            'final_testing_mode' => $this->testing_mode,
            'site_key_used' => $this->get_site_key(),
            'secret_key_used' => substr($this->secret_key, 0, 10) . '...',
            'mode' => $this->get_mode(),
            'environment' => ENVIRONMENT
        ];
    }
}
