<?php
defined('BASEPATH') OR exit('No direct script access allowed');

require_once APPPATH . '../vendor/autoload.php';

use PragmaRX\Google2FA\Google2FA;

/**
 * Google 2FA Library Wrapper for CodeIgniter
 */
class Google2fa_lib {
    
    private $google2fa;
    private $CI;
    
    public function __construct() {
        $this->CI =& get_instance();
        $this->google2fa = new Google2FA();
    }
    
    /**
     * Generate a new secret key
     * @return string
     */
    public function generateSecretKey() {
        return $this->google2fa->generateSecretKey();
    }
    
    /**
     * Get QR Code URL for Google Authenticator setup
     * @param string $company Company name
     * @param string $holder Account holder (admin email)
     * @param string $secret Secret key
     * @return string QR Code URL
     */
    public function getQRCodeUrl($company, $holder, $secret) {
        // Create the otpauth URL manually to ensure it's correct
        $otpauth_url = 'otpauth://totp/' . urlencode($company . ':' . $holder) . '?secret=' . $secret . '&issuer=' . urlencode($company);

        // Generate QR code using QR Server API (more reliable than Google Charts)
        $qr_code_url = 'https://api.qrserver.com/v1/create-qr-code/?size=200x200&data=' . urlencode($otpauth_url);

        return $qr_code_url;
    }
    
    /**
     * Verify the TOTP code
     * @param string $secret Secret key
     * @param string $code User provided code
     * @param int $window Time window (default 1 = 30 seconds before/after)
     * @return bool
     */
    public function verifyKey($secret, $code, $window = 1) {
        return $this->google2fa->verifyKey($secret, $code, $window);
    }
    
    /**
     * Get current timestamp for TOTP
     * @return int
     */
    public function getCurrentOtp($secret) {
        return $this->google2fa->getCurrentOtp($secret);
    }
    
    /**
     * Generate backup codes
     * @param int $count Number of backup codes to generate
     * @return array
     */
    public function generateBackupCodes($count = 10) {
        $codes = [];
        for ($i = 0; $i < $count; $i++) {
            $codes[] = strtoupper(substr(md5(uniqid(rand(), true)), 0, 8));
        }
        return $codes;
    }
}
