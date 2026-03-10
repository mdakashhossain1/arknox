<?php
defined('BASEPATH') or exit('No direct script access allowed');

class PhoneOtp_model extends CI_Model
{
    private $table = 'phone_otp_verification';
    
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
     * Store OTP for a phone number
     * 
     * @param string $phone Phone number
     * @param string $otp OTP to store
     * @param int $expiry_minutes Minutes until OTP expires
     * @return bool Success status
     */
    public function store_otp($phone, $otp, $expiry_minutes = 10)
    {
        // Rate limiting: Allow only 5 attempts per hour
        $attempts = $this->get_otp_attempts($phone, 60);
        if ($attempts >= 5) {
            log_message('error', 'Rate limit exceeded for phone: ' . $phone);
            return false;
        }

        // Delete any existing OTPs for this phone
        $this->db->where('phone', $phone);
        $this->db->delete($this->table);

        // Calculate expiry time
        $expires_at = date('Y-m-d H:i:s', strtotime("+{$expiry_minutes} minutes"));
        
        // Insert new OTP
        $data = [
            'phone' => $phone,
            'otp' => $otp,
            'created_at' => date('Y-m-d H:i:s'),
            'expires_at' => $expires_at,
            'is_verified' => 0
        ];
        
        return $this->db->insert($this->table, $data);
    }
    
    /**
     * Validate OTP for a phone number
     *
     * @param string $phone Phone number
     * @param string $otp OTP to validate
     * @return bool Is OTP valid
     */
    public function validate_otp($phone, $otp)
    {
        $this->db->where('phone', $phone);
        $this->db->where('otp', $otp);
        $this->db->where('expires_at >', date('Y-m-d H:i:s'));
        $this->db->where('is_verified', 0);
        $query = $this->db->get($this->table);

        if ($query->num_rows() > 0) {
            log_message('info', 'OTP validation successful for phone: ' . $phone);
        } else {
            log_message('error', 'Invalid OTP attempt for phone: ' . $phone . ', OTP: ' . $otp);
        }

        return $query->num_rows() > 0;
    }
    
    /**
     * Delete OTP after use
     * 
     * @param string $phone Phone number
     * @return bool Success status
     */
    public function delete_otp($phone)
    {
        $this->db->where('phone', $phone);
        return $this->db->delete($this->table);
    }
    
    /**
     * Mark phone number as verified in session
     *
     * @param string $phone Phone number
     * @return bool Success status
     */
    public function mark_phone_verified($phone)
    {
        $CI =& get_instance();
        $CI->load->library('session');

        $verified_phones = $CI->session->userdata('verified_phones') ?: [];

        if (!in_array($phone, $verified_phones)) {
            $verified_phones[] = $phone;
            $CI->session->set_userdata('verified_phones', $verified_phones);
        }

        return true;
    }

    /**
     * Check if phone number is already verified
     * Since we delete OTPs after verification, we'll use a session-based approach
     *
     * @param string $phone Phone number
     * @return bool Is phone verified
     */
    public function is_phone_verified($phone)
    {
        $CI =& get_instance();
        $CI->load->library('session');

        $verified_phones = $CI->session->userdata('verified_phones') ?: [];

        return in_array($phone, $verified_phones);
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
     * @param string $phone Phone number
     * @param int $time_window Time window in minutes
     * @return int Number of attempts
     */
    public function get_otp_attempts($phone, $time_window = 60)
    {
        $time_limit = date('Y-m-d H:i:s', strtotime("-{$time_window} minutes"));
        
        $this->db->where('phone', $phone);
        $this->db->where('created_at >', $time_limit);
        $query = $this->db->get($this->table);
        
        return $query->num_rows();
    }
}
