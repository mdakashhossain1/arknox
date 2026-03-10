<?php
defined('BASEPATH') or exit('No direct script access allowed');

class EmailOtp_model extends CI_Model
{
    private $table = 'email_otp_verification';
    
    /**
     * Generate a random OTP
     * 
     * @param int $length Length of OTP
     * @return string Generated OTP
     */
    public function generate_otp($length = 6)
    {
        // Generate a random numeric OTP
        return str_pad(rand(0, pow(10, $length) - 1), $length, '0', STR_PAD_LEFT);
    }
    
    /**
     * Store OTP for an email address
     * 
     * @param string $email Email address
     * @param string $otp OTP to store
     * @param int $expiry_minutes Minutes until OTP expires
     * @return bool Success status
     */
    public function store_otp($email, $otp, $expiry_minutes = 15)
    {
        // Delete any existing OTPs for this email
        $this->db->where('email', $email);
        $this->db->delete($this->table);
        
        // Calculate expiry time
        $expires_at = date('Y-m-d H:i:s', strtotime("+{$expiry_minutes} minutes"));
        
        // Insert new OTP
        $data = [
            'email' => $email,
            'otp' => $otp,
            'created_at' => date('Y-m-d H:i:s'),
            'expires_at' => $expires_at,
            'is_verified' => 0
        ];
        
        return $this->db->insert($this->table, $data);
    }
    
    /**
     * Validate OTP for an email address
     *
     * @param string $email Email address
     * @param string $otp OTP to validate
     * @return bool Is OTP valid
     */
    public function validate_otp($email, $otp)
    {
        $this->db->where('email', $email);
        $this->db->where('otp', $otp);
        $this->db->where('expires_at >', date('Y-m-d H:i:s'));
        $this->db->where('is_verified', 0);
        $query = $this->db->get($this->table);

        return $query->num_rows() > 0;
    }
    
    /**
     * Delete OTP after use
     * 
     * @param string $email Email address
     * @return bool Success status
     */
    public function delete_otp($email)
    {
        $this->db->where('email', $email);
        return $this->db->delete($this->table);
    }
    
    /**
     * Mark email address as verified in session
     *
     * @param string $email Email address
     * @return bool Success status
     */
    public function mark_email_verified($email)
    {
        $CI =& get_instance();
        $CI->load->library('session');

        $verified_emails = $CI->session->userdata('verified_emails') ?: [];

        if (!in_array($email, $verified_emails)) {
            $verified_emails[] = $email;
            $CI->session->set_userdata('verified_emails', $verified_emails);
        }

        return true;
    }

    /**
     * Check if email address is already verified
     * Since we delete OTPs after verification, we'll use a session-based approach
     *
     * @param string $email Email address
     * @return bool Is email verified
     */
    public function is_email_verified($email)
    {
        $CI =& get_instance();
        $CI->load->library('session');

        $verified_emails = $CI->session->userdata('verified_emails') ?: [];

        return in_array($email, $verified_emails);
    }
    
    /**
     * Clean up expired OTPs
     * 
     * @return bool Success status
     */
    public function cleanup_expired_otps()
    {
        $this->db->where('expires_at <', date('Y-m-d H:i:s'));
        return $this->db->delete($this->table);
    }
    
    /**
     * Get OTP attempts count for rate limiting
     * 
     * @param string $email Email address
     * @param int $time_window Time window in minutes
     * @return int Number of attempts
     */
    public function get_otp_attempts($email, $time_window = 60)
    {
        $time_limit = date('Y-m-d H:i:s', strtotime("-{$time_window} minutes"));
        
        $this->db->where('email', $email);
        $this->db->where('created_at >', $time_limit);
        $query = $this->db->get($this->table);
        
        return $query->num_rows();
    }
}
