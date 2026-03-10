<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * SMS Library for Fast2SMS Integration
 * 
 * This library provides methods to send SMS using Fast2SMS API
 * Supports both OTP and DLT template messages
 */
class Sms_lib
{
    private $CI;
    private $config;

    public function __construct()
    {
        $this->CI =& get_instance();
        $this->CI->load->config('sms');
        $this->config = $this->CI->config->item('fast2sms');
    }

    /**
     * Send OTP SMS
     * 
     * @param string $phone Phone number
     * @param string $otp OTP code
     * @return bool Success status
     */
    public function send_otp($phone, $otp)
    {
        $fields = array(
            "variables_values" => $otp,
            "route" => $this->config['route_otp'],
            "numbers" => $phone,
            "sender_id" => $this->config['sender_id'],
            "flash" => $this->config['flash'],
            "language" => "english"
        );

        return $this->send_sms($fields);
    }

    /**
     * Send template-based SMS using DLT route
     * 
     * @param string $template_key Template key from config (e.g., 'birthday_wish')
     * @param string $phone Phone number
     * @param array $variables Array of variables to replace in template
     * @return bool Success status
     */
    public function send_template_sms($template_key, $phone, $variables = [])
    {
        // Get template configuration
        $templates = $this->CI->config->item('sms_templates');
        
        if (!isset($templates[$template_key])) {
            log_message('error', "SMS template '{$template_key}' not found");
            return false;
        }

        $template = $templates[$template_key];
        
        // Prepare variables string (pipe-separated, no trailing pipe)
        $variables_string = implode('|', $variables);

        $fields = array(
            "message" => $template['template_id'],
            "variables_values" => $variables_string,
            "route" => $this->config['route_dlt'],
            "numbers" => $phone,
            "sender_id" => $this->config['sender_id'],
            "flash" => $this->config['flash'],
            "language" => "english"
        );

        return $this->send_sms($fields);
    }

    /**
     * Send birthday wish SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @return bool Success status
     */
    public function send_birthday_wish($phone, $username)
    {
        return $this->send_template_sms('birthday_wish', $phone, [$username]);
    }

    /**
     * Send thank you for shopping SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Purchase amount
     * @return bool Success status
     */
    public function send_thank_you_shopping($phone, $username, $amount)
    {
        return $this->send_template_sms('thank_you_shopping', $phone, [$username, $amount]);
    }

    /**
     * Send payment failed SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Payment amount
     * @return bool Success status
     */
    public function send_payment_failed($phone, $username, $amount)
    {
        return $this->send_template_sms('payment_failed', $phone, [$username, $amount]);
    }

    /**
     * Send project payment received SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Payment amount
     * @return bool Success status
     */
    public function send_project_payment_received($phone, $username, $amount)
    {
        return $this->send_template_sms('project_payment_received', $phone, [$username, $amount]);
    }

    /**
     * Send pending payment notification SMS
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $amount Pending amount
     * @return bool Success status
     */
    public function send_pending_payment_notification($phone, $username, $amount)
    {
        return $this->send_template_sms('pending_payment_notification', $phone, [$username, $amount]);
    }

    /**
     * Send OTP SMS using template
     * 
     * @param string $phone Phone number
     * @param string $username User's name
     * @param string $otp OTP code
     * @return bool Success status
     */
    public function send_otp_template($phone, $username, $otp)
    {
        return $this->send_template_sms('otp_sms', $phone, [$username, $otp]);
    }

    /**
     * Generic method to send SMS via Fast2SMS API using GET method
     *
     * @param array $fields SMS parameters
     * @return bool Success status
     */
    private function send_sms($fields)
    {
        // Build URL parameters as per your DLT specification
        $url_params = array(
            'authorization' => $this->config['api_key'],
            'route' => isset($fields['route']) ? $fields['route'] : 'dlt',
            'sender_id' => $this->config['sender_id'],
            'message' => isset($fields['message']) ? $fields['message'] : '',
            'variables_values' => isset($fields['variables_values']) ? $fields['variables_values'] : '',
            'numbers' => isset($fields['numbers']) ? $fields['numbers'] : '',
            'schedule_time' => isset($fields['schedule_time']) ? $fields['schedule_time'] : '',
            'flash' => $this->config['flash'],
            'language' => isset($fields['language']) ? $fields['language'] : 'english'
        );

        // Build the complete URL
        $complete_url = $this->config['api_url'] . '?' . http_build_query($url_params);

        $curl = curl_init();

        curl_setopt_array($curl, array(
            CURLOPT_URL => $complete_url,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_ENCODING => "",
            CURLOPT_MAXREDIRS => 10,
            CURLOPT_TIMEOUT => 30,
            CURLOPT_SSL_VERIFYHOST => 0,
            CURLOPT_SSL_VERIFYPEER => 0,
            CURLOPT_HTTP_VERSION => CURL_HTTP_VERSION_1_1,
            CURLOPT_CUSTOMREQUEST => "GET", // Changed to GET method as per your specification
        ));

        $response = curl_exec($curl);
        $http_code = curl_getinfo($curl, CURLINFO_HTTP_CODE);
        $err = curl_error($curl);

        curl_close($curl);

        if ($err) {
            log_message('error', 'Fast2SMS cURL Error: ' . $err);
            return false;
        }

        // Log the response for debugging
        log_message('debug', 'Fast2SMS Response: ' . $response);
        log_message('debug', 'Fast2SMS URL: ' . $complete_url);

        // Check if HTTP status is 200
        if ($http_code == 200) {
            $response_data = json_decode($response, true);
            if (isset($response_data['return']) && $response_data['return'] == true) {
                log_message('info', 'SMS sent successfully to: ' . $url_params['numbers']);
                return true;
            }
        }

        log_message('error', 'Fast2SMS API failed. HTTP Code: ' . $http_code . ', Response: ' . $response);
        return false;
    }

    /**
     * Get available SMS templates
     * 
     * @return array Available templates
     */
    public function get_templates()
    {
        return $this->CI->config->item('sms_templates');
    }

    /**
     * Validate phone number format
     * 
     * @param string $phone Phone number
     * @return bool Valid phone number
     */
    public function validate_phone($phone)
    {
        // Remove any non-numeric characters except +
        $phone = preg_replace('/[^0-9+]/', '', $phone);
        
        // Check if it's a valid Indian mobile number
        if (preg_match('/^(\+91|91|0)?[6-9]\d{9}$/', $phone)) {
            return true;
        }
        
        return false;
    }

    /**
     * Format phone number for SMS
     * 
     * @param string $phone Phone number
     * @return string Formatted phone number
     */
    public function format_phone($phone)
    {
        // Remove any non-numeric characters except +
        $phone = preg_replace('/[^0-9+]/', '', $phone);
        
        // Remove leading +91, 91, or 0 if present
        $phone = preg_replace('/^(\+91|91|0)/', '', $phone);
        
        return $phone;
    }
}
