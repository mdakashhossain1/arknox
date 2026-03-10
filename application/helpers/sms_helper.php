<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * SMS Helper Functions
 * 
 * Helper functions for sending SMS messages using Fast2SMS
 */

if (!function_exists('send_sms_template')) {
    /**
     * Send template-based SMS
     * 
     * @param string $template_key Template key (birthday_wish, thank_you_shopping, etc.)
     * @param string $phone Phone number
     * @param array $variables Variables for the template
     * @return bool Success status
     */
    function send_sms_template($template_key, $phone, $variables = [])
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_template_sms($template_key, $phone, $variables);
    }
}

if (!function_exists('send_birthday_sms')) {
    /**
     * Send birthday wish SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @return bool Success status
     */
    function send_birthday_sms($phone, $username)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_birthday_wish($phone, $username);
    }
}

if (!function_exists('send_thank_you_shopping_sms')) {
    /**
     * Send thank you for shopping SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Purchase amount
     * @return bool Success status
     */
    function send_thank_you_shopping_sms($phone, $username, $amount)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_thank_you_shopping($phone, $username, $amount);
    }
}

if (!function_exists('send_payment_failed_sms')) {
    /**
     * Send payment failed SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Payment amount
     * @return bool Success status
     */
    function send_payment_failed_sms($phone, $username, $amount)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_payment_failed($phone, $username, $amount);
    }
}

if (!function_exists('send_project_payment_received_sms')) {
    /**
     * Send project payment received SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Payment amount
     * @return bool Success status
     */
    function send_project_payment_received_sms($phone, $username, $amount)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_project_payment_received($phone, $username, $amount);
    }
}

if (!function_exists('send_pending_payment_sms')) {
    /**
     * Send pending payment notification SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Pending amount
     * @return bool Success status
     */
    function send_pending_payment_sms($phone, $username, $amount)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_pending_payment_notification($phone, $username, $amount);
    }
}

if (!function_exists('send_otp_template_sms')) {
    /**
     * Send OTP SMS using template
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $otp OTP code
     * @return bool Success status
     */
    function send_otp_template_sms($phone, $username, $otp)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->send_otp_template($phone, $username, $otp);
    }
}

if (!function_exists('validate_phone_number')) {
    /**
     * Validate phone number format
     * 
     * @param string $phone Phone number
     * @return bool Valid phone number
     */
    function validate_phone_number($phone)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->validate_phone($phone);
    }
}

if (!function_exists('format_phone_number')) {
    /**
     * Format phone number for SMS
     * 
     * @param string $phone Phone number
     * @return string Formatted phone number
     */
    function format_phone_number($phone)
    {
        $CI =& get_instance();
        $CI->load->library('sms_lib');
        
        return $CI->sms_lib->format_phone($phone);
    }
}
