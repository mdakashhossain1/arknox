<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class TwoFactor_model extends CI_Model {
    
    public function __construct() {
        parent::__construct();
    }
    
    /**
     * Enable 2FA for an admin
     * @param int $admin_id
     * @param string $secret
     * @return bool
     */
    public function enable_2fa($admin_id, $secret) {
        $data = [
            'google_2fa_secret' => $secret,
            'is_2fa_enabled' => 1
        ];
        
        $this->db->where('id', $admin_id);
        return $this->db->update('admins', $data);
    }
    
    /**
     * Disable 2FA for an admin
     * @param int $admin_id
     * @return bool
     */
    public function disable_2fa($admin_id) {
        $data = [
            'google_2fa_secret' => null,
            'is_2fa_enabled' => 0
        ];
        
        $this->db->where('id', $admin_id);
        return $this->db->update('admins', $data);
    }
    
    /**
     * Get admin's 2FA secret
     * @param int $admin_id
     * @return string|null
     */
    public function get_2fa_secret($admin_id) {
        $this->db->select('google_2fa_secret');
        $this->db->where('id', $admin_id);
        $query = $this->db->get('admins');
        
        if ($query->num_rows() > 0) {
            return $query->row()->google_2fa_secret;
        }
        
        return null;
    }
    
    /**
     * Check if admin has 2FA enabled
     * @param int $admin_id
     * @return bool
     */
    public function is_2fa_enabled($admin_id) {
        $this->db->select('is_2fa_enabled');
        $this->db->where('id', $admin_id);
        $query = $this->db->get('admins');
        
        if ($query->num_rows() > 0) {
            return (bool) $query->row()->is_2fa_enabled;
        }
        
        return false;
    }
    
    /**
     * Get admin by email with 2FA info
     * @param string $email
     * @return array|null
     */
    public function get_admin_with_2fa($email) {
        $this->db->where('email', $email);
        $query = $this->db->get('admins');
        
        if ($query->num_rows() > 0) {
            return $query->row_array();
        }
        
        return null;
    }
    
    /**
     * Store temporary 2FA secret during setup
     * @param int $admin_id
     * @param string $secret
     * @return bool
     */
    public function store_temp_secret($admin_id, $secret) {
        $this->db->where('id', $admin_id);
        return $this->db->update('admins', ['google_2fa_secret' => $secret]);
    }
    
    /**
     * Log 2FA attempt for rate limiting
     * @param int $admin_id
     * @param bool $success
     * @return bool
     */
    public function log_2fa_attempt($admin_id, $success = false) {
        $data = [
            'admin_id' => $admin_id,
            'success' => $success ? 1 : 0,
            'attempt_time' => date('Y-m-d H:i:s'),
            'ip_address' => $this->input->ip_address()
        ];
        
        return $this->db->insert('admin_2fa_attempts', $data);
    }
    
    /**
     * Get failed 2FA attempts in last hour
     * @param int $admin_id
     * @return int
     */
    public function get_failed_attempts($admin_id) {
        $this->db->where('admin_id', $admin_id);
        $this->db->where('success', 0);
        $this->db->where('attempt_time >', date('Y-m-d H:i:s', strtotime('-1 hour')));

        return $this->db->count_all_results('admin_2fa_attempts');
    }

    /**
     * Create a remember me token for admin
     * @param int $admin_id
     * @param int $days Number of days to remember (default 30)
     * @return string|false Token string or false on failure
     */
    public function create_remember_token($admin_id, $days = 30) {
        // Generate a secure random token
        $token = bin2hex(random_bytes(32));

        // Calculate expiration date
        $expires_at = date('Y-m-d H:i:s', strtotime("+{$days} days"));

        // Get user info for logging
        $ip_address = $this->input->ip_address();
        $user_agent = $this->input->user_agent();

        $data = [
            'admin_id' => $admin_id,
            'token' => $token,
            'expires_at' => $expires_at,
            'ip_address' => $ip_address,
            'user_agent' => $user_agent
        ];

        if ($this->db->insert('admin_remember_tokens', $data)) {
            return $token;
        }

        return false;
    }

    /**
     * Validate remember me token
     * @param string $token
     * @return array|false Admin data or false if invalid
     */
    public function validate_remember_token($token) {
        if (empty($token)) {
            return false;
        }

        $this->db->select('art.*, a.id, a.email, a.username, a.is_2fa_enabled');
        $this->db->from('admin_remember_tokens art');
        $this->db->join('admins a', 'art.admin_id = a.id');
        $this->db->where('art.token', $token);
        $this->db->where('art.expires_at >', date('Y-m-d H:i:s'));

        $query = $this->db->get();

        if ($query->num_rows() > 0) {
            return $query->row_array();
        }

        return false;
    }

    /**
     * Delete remember me token
     * @param string $token
     * @return bool
     */
    public function delete_remember_token($token) {
        $this->db->where('token', $token);
        return $this->db->delete('admin_remember_tokens');
    }

    /**
     * Delete all remember me tokens for admin
     * @param int $admin_id
     * @return bool
     */
    public function delete_admin_remember_tokens($admin_id) {
        $this->db->where('admin_id', $admin_id);
        return $this->db->delete('admin_remember_tokens');
    }

    /**
     * Clean up expired remember me tokens
     * @return bool
     */
    public function cleanup_expired_tokens() {
        $this->db->where('expires_at <', date('Y-m-d H:i:s'));
        return $this->db->delete('admin_remember_tokens');
    }

    /**
     * Get remember me token from cookie
     * @return string|null
     */
    public function get_remember_token_from_cookie() {
        return $this->input->cookie('admin_remember_token');
    }

    /**
     * Set remember me cookie
     * @param string $token
     * @param int $days
     * @return void
     */
    public function set_remember_cookie($token, $days = 30) {
        $expire = time() + ($days * 24 * 60 * 60); // Convert days to seconds
        setcookie('admin_remember_token', $token, $expire, '/', '', false, true); // HttpOnly for security
    }

    /**
     * Delete remember me cookie
     * @return void
     */
    public function delete_remember_cookie() {
        setcookie('admin_remember_token', '', time() - 3600, '/', '', false, true);
    }

    // ==================== USER REMEMBER ME FUNCTIONALITY ====================

    /**
     * Create a remember me token for user
     * @param int $user_id
     * @param int $days Number of days to remember (default 30)
     * @return string|false Token string or false on failure
     */
    public function create_user_remember_token($user_id, $days = 30) {
        // Generate a secure random token
        $token = bin2hex(random_bytes(32));

        // Calculate expiration date
        $expires_at = date('Y-m-d H:i:s', strtotime("+{$days} days"));

        // Get user info for logging
        $ip_address = $this->input->ip_address();
        $user_agent = $this->input->user_agent();

        $data = [
            'user_id' => $user_id,
            'token' => $token,
            'expires_at' => $expires_at,
            'ip_address' => $ip_address,
            'user_agent' => $user_agent
        ];

        if ($this->db->insert('user_remember_tokens', $data)) {
            return $token;
        }

        return false;
    }

    /**
     * Validate user remember me token
     * @param string $token
     * @return array|false User data or false if invalid
     */
    public function validate_user_remember_token($token) {
        if (empty($token)) {
            return false;
        }

        $this->db->select('urt.*, u.id, u.email, u.first_name, u.last_name');
        $this->db->from('user_remember_tokens urt');
        $this->db->join('users u', 'urt.user_id = u.id');
        $this->db->where('urt.token', $token);
        $this->db->where('urt.expires_at >', date('Y-m-d H:i:s'));

        $query = $this->db->get();

        if ($query->num_rows() > 0) {
            return $query->row_array();
        }

        return false;
    }

    /**
     * Delete a specific user remember me token
     * @param string $token
     * @return bool
     */
    public function delete_user_remember_token($token) {
        return $this->db->delete('user_remember_tokens', ['token' => $token]);
    }

    /**
     * Delete all remember me tokens for a user
     * @param int $user_id
     * @return bool
     */
    public function delete_user_remember_tokens($user_id) {
        return $this->db->delete('user_remember_tokens', ['user_id' => $user_id]);
    }

    /**
     * Cleanup expired user remember tokens
     * @return int Number of deleted tokens
     */
    public function cleanup_expired_user_tokens() {
        $this->db->where('expires_at <', date('Y-m-d H:i:s'));
        $this->db->delete('user_remember_tokens');
        return $this->db->affected_rows();
    }

    /**
     * Get user remember me token from cookie
     * @return string|null
     */
    public function get_user_remember_token_from_cookie() {
        return $this->input->cookie('user_remember_token');
    }

    /**
     * Set user remember me cookie
     * @param string $token
     * @param int $days
     * @return void
     */
    public function set_user_remember_cookie($token, $days = 30) {
        $expire = time() + ($days * 24 * 60 * 60); // Convert days to seconds
        setcookie('user_remember_token', $token, $expire, '/', '', false, true); // HttpOnly for security
    }

    /**
     * Delete user remember me cookie
     * @return void
     */
    public function delete_user_remember_cookie() {
        setcookie('user_remember_token', '', time() - 3600, '/', '', false, true);
    }
}
