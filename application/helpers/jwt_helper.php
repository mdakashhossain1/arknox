<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * JWT Helper
 * 
 * This helper provides functions for JWT token generation and validation
 */

if (!function_exists('generate_jwt')) {
    /**
     * Generate a JWT token
     * 
     * @param array $payload The data to be encoded in the JWT
     * @param string $key The secret key for signing
     * @param int $expiry Expiry time in seconds (default: 3600 seconds / 1 hour)
     * @return string The JWT token
     */
    function generate_jwt($payload, $key, $expiry = 3600) {
        // Header
        $header = [
            'alg' => 'HS256',
            'typ' => 'JWT'
        ];
        
        // Add expiry time to payload
        $payload['exp'] = time() + $expiry;
        $payload['iat'] = time(); // Issued at time
        
        // Encode header and payload
        $header_encoded = base64url_encode(json_encode($header));
        $payload_encoded = base64url_encode(json_encode($payload));
        
        // Create signature
        $signature = hash_hmac('sha256', "$header_encoded.$payload_encoded", $key, true);
        $signature_encoded = base64url_encode($signature);
        
        // Create JWT token
        return "$header_encoded.$payload_encoded.$signature_encoded";
    }
}

if (!function_exists('validate_jwt')) {
    /**
     * Validate a JWT token
     * 
     * @param string $token The JWT token to validate
     * @param string $key The secret key for verification
     * @return array|bool The decoded payload if valid, false otherwise
     */
    function validate_jwt($token, $key) {
        // Split token into parts
        $parts = explode('.', $token);
        
        if (count($parts) !== 3) {
            return false;
        }
        
        list($header_encoded, $payload_encoded, $signature_encoded) = $parts;
        
        // Verify signature
        $signature = base64url_decode($signature_encoded);
        $expected_signature = hash_hmac('sha256', "$header_encoded.$payload_encoded", $key, true);
        
        if (!hash_equals($signature, $expected_signature)) {
            return false;
        }
        
        // Decode payload
        $payload = json_decode(base64url_decode($payload_encoded), true);
        
        // Check if token has expired
        if (isset($payload['exp']) && $payload['exp'] < time()) {
            return false;
        }
        
        return $payload;
    }
}

if (!function_exists('base64url_encode')) {
    /**
     * Base64URL encode
     * 
     * @param string $data The data to encode
     * @return string The encoded data
     */
    function base64url_encode($data) {
        return rtrim(strtr(base64_encode($data), '+/', '-_'), '=');
    }
}

if (!function_exists('base64url_decode')) {
    /**
     * Base64URL decode
     * 
     * @param string $data The data to decode
     * @return string The decoded data
     */
    function base64url_decode($data) {
        return base64_decode(strtr($data, '-_', '+/'));
    }
}
