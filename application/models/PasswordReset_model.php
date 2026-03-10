<?php
defined('BASEPATH') or exit('No direct script access allowed');

class PasswordReset_model extends CI_Model
{
    private $table = 'password_reset_tokens';
    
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
     * Store OTP for a user
     * 
     * @param string $email User email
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
            'token' => $otp,
            'created_at' => date('Y-m-d H:i:s'),
            'expires_at' => $expires_at
        ];
        
        return $this->db->insert($this->table, $data);
    }
    
    /**
     * Validate OTP for a user
     * 
     * @param string $email User email
     * @param string $otp OTP to validate
     * @return bool Is OTP valid
     */
    public function validate_otp($email, $otp)
    {
        $this->db->where('email', $email);
        $this->db->where('token', $otp);
        $this->db->where('expires_at >', date('Y-m-d H:i:s'));
        $query = $this->db->get($this->table);
        
        return $query->num_rows() > 0;
    }
    
    /**
     * Delete OTP after use
     * 
     * @param string $email User email
     * @return bool Success status
     */
    public function delete_otp($email)
    {
        $this->db->where('email', $email);
        return $this->db->delete($this->table);
    }
    
    /**
     * Check if email exists in users table
     * 
     * @param string $email Email to check
     * @return bool Does email exist
     */
    public function email_exists($email)
    {
        $this->db->where('email', $email);
        $query = $this->db->get('users');
        
        return $query->num_rows() > 0;
    }
    
    /**
     * Update user password
     * 
     * @param string $email User email
     * @param string $password New password (already hashed)
     * @return bool Success status
     */
    public function update_password($email, $password)
    {
        $this->db->where('email', $email);
        return $this->db->update('users', ['password' => $password]);
    }
}
