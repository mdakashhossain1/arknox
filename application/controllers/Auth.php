<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Auth extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model('User_model');
        $this->load->model('PhoneOtp_model'); // Load Phone OTP model
        $this->load->model('EmailOtp_model'); // Load Email OTP model
        $this->load->model('Settings_model'); // Load Settings model for SMTP settings
        $this->load->library(['form_validation', 'session']);
        $this->load->helper(['security', 'mail']);
        $this->load->config('sms'); // Load SMS configuration
    }

    public function register()
    {
        $data['title'] = "Register";
        $this->load->view('register', $data);
    }

    public function check_user_exists()
    {
        $field = $this->input->post('field');
        $value = $this->input->post('value');

        // Validate input fields to prevent unexpected values
        $allowed_fields = ['exampleUsername', 'exampleInputEmail', 'phone'];
        if (!in_array($field, $allowed_fields)) {
            echo json_encode(['status' => 'error', 'message' => 'Invalid field.']);
            return;
        }

        $db_field = '';
        switch ($field) {
            case 'exampleUsername':
                $db_field = 'username';
                break;
            case 'exampleInputEmail':
                $db_field = 'email';
                break;
            case 'phone':
                $db_field = 'phone';
                break;
        }

        // Check if the value already exists in the database
        $exists = $this->User_model->is_user_exists($db_field, $value);

        if ($exists) {
            echo json_encode([
                'status' => 'exists',
                'field' => $db_field,
                'message' => ucfirst($db_field) . ' already exists.'
            ]);
        } else {
            echo json_encode(['status' => 'available']);
        }
    }


    public function register_user()
    {

        // Implement rate limiting
        $ip = $this->input->ip_address();
        $maxAttempts = 5;
        $lockoutTime = 15 * 60; // 15 minutes

        if ($this->is_rate_limited($ip, $maxAttempts, $lockoutTime)) {
            echo json_encode(['success' => false, 'error' => 'Too many registration attempts. Please try again later.']);
            return;
        }

        // Set form validation rules
        $this->form_validation->set_rules('exampleFirstName', 'First Name', 'required|trim|htmlspecialchars');
        $this->form_validation->set_rules('exampleLastName', 'Last Name', 'required|trim|htmlspecialchars');
        $this->form_validation->set_rules('exampleUsername', 'Username', 'required|trim|alpha_numeric|min_length[3]|max_length[20]|is_unique[users.username]');
        $this->form_validation->set_rules('exampleInputEmail', 'Email', 'required|trim|valid_email|is_unique[users.email]|max_length[50]');
        $this->form_validation->set_rules('phone', 'Phone Number', 'required|regex_match[/^\d{10}$/]');
        $this->form_validation->set_rules('phoneVerified', 'Phone Verification', 'required|in_list[1]');
        $this->form_validation->set_message('regex_match', 'The Password must include at least one uppercase letter and one number.');
        $this->form_validation->set_message('in_list', 'Phone number must be verified before registration.');
        $this->form_validation->set_rules('exampleInputPassword', 'Password', 'required|min_length[8]|max_length[20]|regex_match[/^(?=.*[A-Z])(?=.*\d).+$/]');
        $this->form_validation->set_rules('exampleRepeatPassword', 'Repeat Password', 'required|matches[exampleInputPassword]');

        // Run validation
        if ($this->form_validation->run() == FALSE) {
            echo json_encode(['success' => false, 'error' => validation_errors()]);
            return;
        }

        // Additional check: Verify that the phone number was actually verified via OTP
        $phone = $this->input->post('phone');
        $phoneVerified = $this->input->post('phoneVerified');

        if ($phoneVerified !== '1' || !$this->PhoneOtp_model->is_phone_verified($phone)) {
            echo json_encode(['success' => false, 'error' => 'Phone number must be verified before registration.']);
            return;
        }

        // Additional check: Verify that the email was actually verified via OTP
        $email = $this->input->post('exampleInputEmail');
        $emailVerified = $this->input->post('emailVerified');

        if ($emailVerified !== '1' || !$this->EmailOtp_model->is_email_verified($email)) {
            echo json_encode(['success' => false, 'error' => 'Email address must be verified before registration.']);
            return;
        }

        // Prepare user data, sanitize inputs
        $data = [
            'first_name' => html_escape($this->input->post('exampleFirstName', TRUE)),
            'last_name' => html_escape($this->input->post('exampleLastName', TRUE)),
            'username' => html_escape($this->input->post('exampleUsername', TRUE)),
            'email' => html_escape($this->input->post('exampleInputEmail', TRUE)),
            'phone' => html_escape($this->input->post('phone', TRUE)),
            'password' => password_hash($this->input->post('exampleInputPassword', TRUE), PASSWORD_BCRYPT)
        ];

        // Logging user data securely (excluding password)
        $log_data = $data;
        unset($log_data['password']);
        log_message('info', 'User data for insertion: ' . print_r($log_data, true));

        // Insert user into the database within a transaction
        $this->db->trans_start();
        $inserted = $this->User_model->insert_user($data);
        $this->db->trans_complete();

        // Handle transaction outcome
        if ($this->db->trans_status() && $inserted) {
            // Clear verified phones and emails from session after successful registration
            $this->session->unset_userdata('verified_phones');
            $this->session->unset_userdata('verified_emails');

            // Log successful registration
            log_message('info', 'User registered successfully: ' . $data['email']);

            // Send welcome email after successful registration
            $email_result = $this->send_welcome_email($data['email'], $data['first_name']);

            if ($email_result['success']) {
                log_message('info', 'Welcome email sent successfully to: ' . $data['email']);
                echo json_encode(['success' => true]);
            } else {
                log_message('error', 'Failed to send welcome email to: ' . $data['email'] . ' but registration was successful');
                // Return success even if email fails - don't block registration for email issues
                echo json_encode(['success' => true, 'email_warning' => 'Registration successful, but failed to send welcome email.']);
            }
        } else {
            log_message('error', 'Failed to register user: ' . $data['email'] . '. DB Transaction status: ' . ($this->db->trans_status() ? 'OK' : 'Failed'));
            echo json_encode(['success' => false, 'error' => 'Failed to register user.']);
        }
    }

    // rate limit
    private function is_rate_limited($ip, $maxAttempts, $lockoutTime)
    {
        $this->load->library('session');
        $attempts = $this->session->userdata('registration_attempts_' . $ip) || 0;

        if ($attempts >= $maxAttempts) {
            $firstAttemptTime = $this->session->userdata('registration_first_attempt_' . $ip);
            if (time() - $firstAttemptTime < $lockoutTime) {
                return true;
            } else {
                // Reset attempts after lockout period
                $this->session->unset_userdata(['registration_attempts_' . $ip, 'registration_first_attempt_' . $ip]);
                return false;
            }
        }

        if ($attempts == 0) {
            $this->session->set_userdata('registration_first_attempt_' . $ip, time());
        }

        $this->session->set_userdata('registration_attempts_' . $ip, $attempts + 8);
        return false;
    }

    /**
     * Sends welcome email to new users
     *
     * @param string $to_email Recipient email address
     * @param string $first_name Recipient first name
     * @return array Array with 'success' (bool) and 'message' (string) keys
     */
    private function send_welcome_email($to_email, $first_name)
    {
        log_message('debug', 'Preparing to send welcome email to: ' . $to_email);

        // Prepare data for the email template
        $data = ['first_name' => $first_name];

        try {
            // Use the new user-friendly mail function
            $result = send_template_mail_with_user_feedback(
                $to_email,
                'Welcome to ArKnox',
                'emails/welcome_email',
                $data,
                'ArKnox'
            );

            if ($result['success']) {
                log_message('info', 'Welcome email successfully sent to: ' . $to_email);
            } else {
                log_message('error', 'Failed to send welcome email to: ' . $to_email);
            }

            return $result;
        } catch (Exception $e) {
            log_message('error', 'Exception in send_welcome_email: ' . $e->getMessage());
            return [
                'success' => false,
                'message' => 'Failed to send the mail due to a system error.'
            ];
        }
    }

    /**
     * Send OTP to phone number
     */
    public function send_phone_otp()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        $phone = $this->input->post('phone');

        // Validate phone number
        if (empty($phone) || !preg_match('/^\d{10}$/', $phone)) {
            echo json_encode(['success' => false, 'error' => 'Invalid phone number format.']);
            return;
        }

        // Check if phone already exists in users table
        if ($this->User_model->is_user_exists('phone', $phone)) {
            echo json_encode(['success' => false, 'error' => 'Phone number already registered.']);
            return;
        }

        // Rate limiting - max 3 OTP requests per hour per phone
        $attempts = $this->PhoneOtp_model->get_otp_attempts($phone, 60);
        if ($attempts >= 3) {
            echo json_encode(['success' => false, 'error' => 'Too many OTP requests. Please try again after 1 hour.']);
            return;
        }

        // Generate OTP
        $otp = $this->PhoneOtp_model->generate_otp(6);

        // Store OTP in database
        if (!$this->PhoneOtp_model->store_otp($phone, $otp, 10)) {
            echo json_encode(['success' => false, 'error' => 'Failed to generate OTP. Please try again.']);
            return;
        }

        // Send OTP via DLT template (197640)
        $sms_sent = $this->send_sms_otp($phone, $otp, 'User');

        if ($sms_sent) {
            log_message('info', 'OTP sent successfully to phone: ' . $phone);
            echo json_encode(['success' => true, 'message' => 'OTP sent successfully to your phone.']);
        } else {
            // Delete the stored OTP if SMS failed
            $this->PhoneOtp_model->delete_otp($phone);
            log_message('error', 'Failed to send OTP to phone: ' . $phone);
            echo json_encode(['success' => false, 'error' => 'Failed to send OTP. Please try again.']);
        }
    }

    /**
     * Verify phone OTP
     */
    public function verify_phone_otp()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        $phone = $this->input->post('phone');
        $otp = $this->input->post('otp');

        // Validate inputs
        if (empty($phone) || !preg_match('/^\d{10}$/', $phone)) {
            echo json_encode(['success' => false, 'error' => 'Invalid phone number format.']);
            return;
        }

        if (empty($otp) || !preg_match('/^\d{6}$/', $otp)) {
            echo json_encode(['success' => false, 'error' => 'Invalid OTP format.']);
            return;
        }

        // Verify OTP
        if ($this->PhoneOtp_model->validate_otp($phone, $otp)) {
            // Mark phone as verified in session
            $this->PhoneOtp_model->mark_phone_verified($phone);

            // Delete the OTP after successful verification
            $this->PhoneOtp_model->delete_otp($phone);

            log_message('info', 'Phone OTP verified successfully for: ' . $phone . ' - OTP deleted and phone marked as verified');
            echo json_encode(['success' => true, 'message' => 'Phone number verified successfully.']);
        } else {
            log_message('warning', 'Invalid OTP attempt for phone: ' . $phone);
            echo json_encode(['success' => false, 'error' => 'Invalid or expired OTP.']);
        }
    }

    /**
     * Send OTP to email address
     */
    public function send_email_otp()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        $email = $this->input->post('email');

        // Validate email address
        if (empty($email) || !filter_var($email, FILTER_VALIDATE_EMAIL)) {
            echo json_encode(['success' => false, 'error' => 'Invalid email address format.']);
            return;
        }

        // Check if email already exists in users table
        if ($this->User_model->is_user_exists('email', $email)) {
            echo json_encode(['success' => false, 'error' => 'Email address already registered.']);
            return;
        }

        // Rate limiting - max 3 OTP requests per hour per email
        $attempts = $this->EmailOtp_model->get_otp_attempts($email, 60);
        if ($attempts >= 3) {
            echo json_encode(['success' => false, 'error' => 'Too many OTP requests. Please try again after 1 hour.']);
            return;
        }

        // Generate OTP
        $otp = $this->EmailOtp_model->generate_otp(6);

        // Store OTP in database
        if (!$this->EmailOtp_model->store_otp($email, $otp, 15)) {
            echo json_encode(['success' => false, 'error' => 'Failed to generate OTP. Please try again.']);
            return;
        }

        // Send OTP via email
        $email_result = $this->send_otp_email($email, $otp);

        if ($email_result['success']) {
            log_message('info', 'OTP sent successfully to email: ' . $email);
            echo json_encode(['success' => true, 'message' => 'OTP sent successfully to your email.']);
        } else {
            // Delete the stored OTP if email failed
            $this->EmailOtp_model->delete_otp($email);
            log_message('error', 'Failed to send OTP to email: ' . $email);
            echo json_encode(['success' => false, 'error' => 'Failed to send the mail. Please try again later.']);
        }
    }

    /**
     * Verify email OTP
     */
    public function verify_email_otp()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        $email = $this->input->post('email');
        $otp = $this->input->post('otp');

        // Validate inputs
        if (empty($email) || !filter_var($email, FILTER_VALIDATE_EMAIL)) {
            echo json_encode(['success' => false, 'error' => 'Invalid email address format.']);
            return;
        }

        if (empty($otp) || !preg_match('/^\d{6}$/', $otp)) {
            echo json_encode(['success' => false, 'error' => 'Invalid OTP format.']);
            return;
        }

        // Verify OTP
        if ($this->EmailOtp_model->validate_otp($email, $otp)) {
            // Mark email as verified in session
            $this->EmailOtp_model->mark_email_verified($email);

            // Delete the OTP after successful verification
            $this->EmailOtp_model->delete_otp($email);

            log_message('info', 'Email OTP verified successfully for: ' . $email . ' - OTP deleted and email marked as verified');
            echo json_encode(['success' => true, 'message' => 'Email address verified successfully.']);
        } else {
            log_message('warning', 'Invalid OTP attempt for email: ' . $email);
            echo json_encode(['success' => false, 'error' => 'Invalid or expired OTP.']);
        }
    }

    /**
     * Send OTP via email
     *
     * @param string $to_email Recipient email
     * @param string $otp OTP to send
     * @return array Array with 'success' (bool) and 'message' (string) keys
     */
    private function send_otp_email($to_email, $otp)
    {
        // Prepare data for the email template
        $data = [
            'otp' => $otp,
            'expiry_minutes' => 15 // Match the expiry time set in the model
        ];

        // Send email using the template with user-friendly feedback
        return send_template_mail_with_user_feedback(
            $to_email,
            'Email Verification OTP',
            'emails/email_verification_otp',
            $data,
            'ArKnox'
        );
    }

    /**
     * Send OTP SMS using DLT Template (197640)
     *
     * @param string $phone Phone number
     * @param string $otp OTP to send
     * @param string $username Username for personalization
     * @return bool Success status
     */
    private function send_sms_otp($phone, $otp, $username = 'User')
    {
        // Load SMS library and helper
        $this->load->library('sms_lib');
        $this->load->helper('sms');

        // Format phone number
        $phone = $this->sms_lib->format_phone($phone);

        // Validate phone number
        if (!$this->sms_lib->validate_phone($phone)) {
            log_message('error', 'Invalid phone number format: ' . $phone);
            return false;
        }

        // Send OTP using DLT template (197640)
        return $this->sms_lib->send_otp_template($phone, $username, $otp);
    }
}
