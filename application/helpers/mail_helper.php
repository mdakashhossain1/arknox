<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Mail Helper
 *
 * Helper functions for email operations
 */

if (!function_exists('initialize_mail')) {
    /**
     * Initialize email library with settings from database
     *
     * @return array|false Email library and settings or false on failure
     */
    function initialize_mail() {
        $CI =& get_instance();

        // Load required models and libraries
        $CI->load->model('Settings_model');
        $CI->load->library('email');

        // Get SMTP settings from database (includes localhost Gmail detection)
        $smtp_settings = $CI->Settings_model->get_smtp_settings();

        // Check if we're using Gmail configuration for localhost
        $is_localhost = $CI->Settings_model->is_localhost_from_base_url();
        if ($is_localhost) {
            log_message('info', 'Using Gmail SMTP configuration for localhost development environment.');

            // Validate Gmail settings
            if (empty($smtp_settings['smtp_user']) || empty($smtp_settings['smtp_pass'])) {
                log_message('warning', 'Gmail SMTP credentials not configured in .env file. Please set GMAIL_SMTP_USER and GMAIL_SMTP_PASS.');
            }
        }

        // Check if SMTP settings are properly configured
        if (empty($smtp_settings['smtp_host']) || empty($smtp_settings['smtp_user']) || empty($smtp_settings['smtp_pass'])) {
            log_message('warning', 'SMTP settings are not properly configured. Using fallback settings.');

            // Use fallback settings for development/testing
            $smtp_settings = [
                'protocol' => 'mail', // Use PHP mail() function as fallback
                'smtp_host' => '',
                'smtp_port' => '25',
                'smtp_user' => '',
                'smtp_pass' => '',
                'mailtype' => 'html',
                'smtp_crypto' => '',
                'charset' => 'utf-8',
                'newline' => "\r\n",
                'wordwrap' => true
            ];
        }

        // Initialize email configuration with settings from database
        $config = [
            'protocol'      => $smtp_settings['protocol'],
            'smtp_host'     => $smtp_settings['smtp_host'],
            'smtp_port'     => $smtp_settings['smtp_port'],
            'smtp_user'     => $smtp_settings['smtp_user'],
            'smtp_pass'     => $smtp_settings['smtp_pass'],
            'mailtype'      => $smtp_settings['mailtype'],
            'smtp_crypto'   => $smtp_settings['smtp_crypto'],
            'charset'       => $smtp_settings['charset'],
            'newline'       => $smtp_settings['newline'],
            'wordwrap'      => $smtp_settings['wordwrap'],
            'smtp_timeout'  => isset($smtp_settings['smtp_timeout']) ? $smtp_settings['smtp_timeout'] : 30,
            'smtp_keepalive'=> isset($smtp_settings['smtp_keepalive']) ? $smtp_settings['smtp_keepalive'] : false,
            'smtp_debug'    => isset($smtp_settings['smtp_debug']) ? $smtp_settings['smtp_debug'] : 0
        ];

        // Initialize email library with configuration
        $CI->email->initialize($config);

        return [
            'email' => $CI->email,
            'settings' => $smtp_settings
        ];
    }
}

if (!function_exists('send_mail')) {
    /**
     * Send an email
     *
     * @param string $to Recipient email address
     * @param string $subject Email subject
     * @param string $message Email message (HTML)
     * @param string $from_name Sender name (optional)
     * @param array $attachments Array of file paths to attach (optional)
     * @param array $cc Array of CC email addresses (optional)
     * @param array $bcc Array of BCC email addresses (optional)
     * @return bool Success status
     */
    function send_mail($to, $subject, $message, $from_name = null, $attachments = [], $cc = [], $bcc = []) {
        $mail = initialize_mail();

        if (!$mail) {
            return false;
        }

        $CI =& get_instance();
        $email = $mail['email'];
        $settings = $mail['settings'];

        // Set email parameters
        $email->clear();
        $email->to($to);
        $email->from($settings['smtp_user'], $from_name ?: 'Arknox Technology');
        $email->reply_to('noreply@arknox.in', 'No Reply');
        $email->subject($subject);
        $email->message($message);

        // Add headers to indicate this is a no-reply email
        $email->set_header('X-Auto-Response-Suppress', 'All');
        $email->set_header('Auto-Submitted', 'auto-generated');

        // Add CC recipients if provided
        if (!empty($cc)) {
            $email->cc($cc);
        }

        // Add BCC recipients if provided
        if (!empty($bcc)) {
            $email->bcc($bcc);
        }

        // Add attachments if provided
        if (!empty($attachments)) {
            foreach ($attachments as $attachment) {
                if (file_exists($attachment)) {
                    $email->attach($attachment);
                }
            }
        }

        // Send email with retry logic
        log_message('debug', "Attempting to send email to {$to} with subject: {$subject}");
        log_message('debug', "Email protocol: {$settings['protocol']}");

        $max_retries = 3;
        $retry_delay = 2; // seconds

        for ($attempt = 1; $attempt <= $max_retries; $attempt++) {
            try {
                if ($settings['protocol'] === 'mail') {
                    // When using PHP mail() function, provide more details
                    log_message('debug', "Using PHP mail() function as email transport");

                    // Set additional headers for better delivery
                    $email->set_header('X-Mailer', 'ArKnox Mailer');
                    $email->set_header('MIME-Version', '1.0');
                }

                log_message('debug', "Email send attempt {$attempt}/{$max_retries} to {$to}");

                if ($email->send()) {
                    log_message('info', "Email successfully sent to {$to} on attempt {$attempt}");
                    return true;
                } else {
                    $debug_info = $email->print_debugger();
                    log_message('warning', "Email send attempt {$attempt}/{$max_retries} failed to {$to}: " . $debug_info);

                    // If this is not the last attempt, wait before retrying
                    if ($attempt < $max_retries) {
                        log_message('debug', "Waiting {$retry_delay} seconds before retry...");
                        sleep($retry_delay);
                        $retry_delay *= 2; // Exponential backoff

                        // Clear and reinitialize email for retry
                        $email->clear();
                        $email->to($to);
                        $email->from($settings['smtp_user'], $from_name ?: 'Arknox Technology');
                        $email->reply_to('noreply@arknox.in', 'No Reply');
                        $email->subject($subject);
                        $email->message($message);

                        // Add headers to indicate this is a no-reply email
                        $email->set_header('X-Auto-Response-Suppress', 'All');
                        $email->set_header('Auto-Submitted', 'auto-generated');

                        // Re-add CC, BCC, and attachments if they exist
                        if (!empty($cc)) {
                            $email->cc($cc);
                        }
                        if (!empty($bcc)) {
                            $email->bcc($bcc);
                        }
                        if (!empty($attachments)) {
                            foreach ($attachments as $attachment) {
                                if (file_exists($attachment)) {
                                    $email->attach($attachment);
                                }
                            }
                        }
                    }
                }
            } catch (Exception $e) {
                log_message('error', "Exception on attempt {$attempt}/{$max_retries} while sending email to {$to}: " . $e->getMessage());
                log_message('error', "Exception trace: " . $e->getTraceAsString());

                // If this is not the last attempt, wait before retrying
                if ($attempt < $max_retries) {
                    log_message('debug', "Waiting {$retry_delay} seconds before retry after exception...");
                    sleep($retry_delay);
                    $retry_delay *= 2; // Exponential backoff
                }
            }
        }

        // All attempts failed
        log_message('error', "All {$max_retries} attempts failed to send email to {$to}");
        log_message('debug', "Email settings: " . json_encode($settings));
        return false;
    }
}

if (!function_exists('send_template_mail')) {
    /**
     * Send an email using a template
     *
     * @param string $to Recipient email address
     * @param string $subject Email subject
     * @param string $template Template path
     * @param array $data Data to pass to the template
     * @param string $from_name Sender name (optional)
     * @param array $attachments Array of file paths to attach (optional)
     * @param array $cc Array of CC email addresses (optional)
     * @param array $bcc Array of BCC email addresses (optional)
     * @return bool Success status
     */
    function send_template_mail($to, $subject, $template, $data, $from_name = null, $attachments = [], $cc = [], $bcc = []) {
        $CI =& get_instance();

        log_message('debug', "Preparing to send template email to {$to} using template: {$template}");

        try {
            // Load the parser library
            $CI->load->library('parser');

            // Check if template file exists
            $template_path = APPPATH . 'views/' . $template . '.php';
            if (!file_exists($template_path)) {
                log_message('error', "Email template not found: {$template_path}");
                return false;
            }

            // Parse the template
            $message = $CI->parser->parse($template, $data, true);

            if (empty($message)) {
                log_message('error', "Empty message after parsing template: {$template}");
                return false;
            }

            log_message('debug', "Template parsed successfully, sending email to {$to}");

            // Try to send using the regular mail function first
            $result = send_mail($to, $subject, $message, $from_name, $attachments, $cc, $bcc);

            // If regular mail fails, try the fallback method
            if (!$result) {
                log_message('warning', "Regular mail sending failed, trying fallback method for {$to}");
                $result = send_mail_fallback($to, $subject, $message, $from_name);

                if ($result) {
                    log_message('info', "Fallback method succeeded for {$to}");
                } else {
                    log_message('error', "Both regular and fallback methods failed for {$to}");
                }
            }

            return $result;
        } catch (Exception $e) {
            log_message('error', "Exception in send_template_mail: " . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('send_mail_fallback')) {
    /**
     * Fallback function to send email using PHP's mail() function directly
     *
     * @param string $to Recipient email address
     * @param string $subject Email subject
     * @param string $message Email message (HTML)
     * @param string $from_name Sender name
     * @return bool Success status
     */
    function send_mail_fallback($to, $subject, $message, $from_name = 'ArKnox') {
        log_message('debug', "Using mail fallback method to send email to {$to}");

        // Set headers
        $headers = "MIME-Version: 1.0" . "\r\n";
        $headers .= "Content-type:text/html;charset=UTF-8" . "\r\n";
        $headers .= "From: {$from_name} <noreply@arknox.in>" . "\r\n";
        $headers .= "Reply-To: No Reply <noreply@arknox.in>" . "\r\n";
        $headers .= "X-Auto-Response-Suppress: All" . "\r\n";
        $headers .= "Auto-Submitted: auto-generated" . "\r\n";

        // Try to send the email using PHP's mail() function
        $result = @mail($to, $subject, $message, $headers);

        if ($result) {
            log_message('info', "Fallback email successfully sent to {$to}");
        } else {
            log_message('error', "Fallback email failed to send to {$to}");
        }

        return $result;
    }
}

if (!function_exists('send_mail_with_user_feedback')) {
    /**
     * Send mail with user-friendly error messages
     * 
     * This function wraps the regular send_mail function and returns
     * structured feedback that can be easily displayed to users
     *
     * @param string $to Recipient email address
     * @param string $subject Email subject
     * @param string $message Email message (HTML)
     * @param string $from_name Sender name (optional)
     * @param array $attachments Array of file paths to attach (optional)
     * @param array $cc Array of CC email addresses (optional)
     * @param array $bcc Array of BCC email addresses (optional)
     * @return array Array with 'success' (bool) and 'message' (string) keys
     */
    function send_mail_with_user_feedback($to, $subject, $message, $from_name = null, $attachments = [], $cc = [], $bcc = []) {
        $result = send_mail($to, $subject, $message, $from_name, $attachments, $cc, $bcc);
        
        if ($result) {
            return [
                'success' => true,
                'message' => 'Email sent successfully'
            ];
        } else {
            return [
                'success' => false,
                'message' => 'Failed to send the mail. Please try again later or contact support if the problem persists.'
            ];
        }
    }
}

if (!function_exists('send_template_mail_with_user_feedback')) {
    /**
     * Send template mail with user-friendly error messages
     * 
     * This function wraps the regular send_template_mail function and returns
     * structured feedback that can be easily displayed to users
     *
     * @param string $to Recipient email address
     * @param string $subject Email subject
     * @param string $template Template path
     * @param array $data Data to pass to the template
     * @param string $from_name Sender name (optional)
     * @param array $attachments Array of file paths to attach (optional)
     * @param array $cc Array of CC email addresses (optional)
     * @param array $bcc Array of BCC email addresses (optional)
     * @return array Array with 'success' (bool) and 'message' (string) keys
     */
    function send_template_mail_with_user_feedback($to, $subject, $template, $data, $from_name = null, $attachments = [], $cc = [], $bcc = []) {
        $result = send_template_mail($to, $subject, $template, $data, $from_name, $attachments, $cc, $bcc);
        
        if ($result) {
            return [
                'success' => true,
                'message' => 'Email sent successfully'
            ];
        } else {
            return [
                'success' => false,
                'message' => 'Failed to send the mail. Please try again later or contact support if the problem persists.'
            ];
        }
    }
}

if (!function_exists('ordinal_suffix')) {
    /**
     * Add ordinal suffix to a number (1st, 2nd, 3rd, etc.)
     *
     * @param int $number Number to add suffix to
     * @return string Ordinal suffix
     */
    function ordinal_suffix($number) {
        $ends = ['th','st','nd','rd','th','th','th','th','th','th'];
        if ((($number % 100) >= 11) && (($number % 100) <= 13)) {
            return 'th';
        } else {
            return $ends[$number % 10];
        }
    }
}
