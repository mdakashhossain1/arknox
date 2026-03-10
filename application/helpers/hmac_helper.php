<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * HMAC Helper
 * 
 * This helper provides functions for HMAC signature generation and validation
 */

if (!function_exists('generate_hmac')) {
    /**
     * Generate an HMAC signature
     * 
     * @param array|string $data The data to sign
     * @param string $key The secret key for signing
     * @param string $algo The algorithm to use (default: sha256)
     * @return string The HMAC signature
     */
    function generate_hmac($data, $key, $algo = 'sha256') {
        // Convert array to string if necessary
        if (is_array($data)) {
            // Sort array by keys to ensure consistent order
            ksort($data);
            $data = json_encode($data);
        }
        
        // Generate HMAC
        return hash_hmac($algo, $data, $key);
    }
}

if (!function_exists('validate_hmac')) {
    /**
     * Validate an HMAC signature
     * 
     * @param array|string $data The data that was signed
     * @param string $signature The signature to validate
     * @param string $key The secret key for verification
     * @param string $algo The algorithm used (default: sha256)
     * @return bool True if valid, false otherwise
     */
    function validate_hmac($data, $signature, $key, $algo = 'sha256') {
        // Convert array to string if necessary
        if (is_array($data)) {
            // Sort array by keys to ensure consistent order
            ksort($data);
            $data = json_encode($data);
        }
        
        // Generate expected HMAC
        $expected_signature = hash_hmac($algo, $data, $key);
        
        // Compare signatures using constant-time comparison
        return hash_equals($expected_signature, $signature);
    }
}

if (!function_exists('generate_nonce')) {
    /**
     * Generate a secure random nonce
     * 
     * @param int $length The length of the nonce (default: 16)
     * @return string The generated nonce
     */
    function generate_nonce($length = 16) {
        return bin2hex(random_bytes($length));
    }
}
