<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Login extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->library('session');
        $this->load->library('form_validation');
        $this->load->library('Google2fa_lib');
        $this->load->library('Advanced_captcha');
        $this->load->model('User_model');
        $this->load->model('TwoFactor_model');
        $this->load->model('Security_model');

        // Check if IP is blocked
        $ip_address = $this->input->ip_address();
        if ($this->Security_model->is_ip_blocked($ip_address)) {
            $this->Security_model->log_security_event(
                'blocked_ip_access_attempt',
                'high',
                null,
                null,
                'Blocked IP attempted to access login page'
            );
            show_error('Access denied. Your IP address has been blocked due to suspicious activity.', 403);
        }
    }

    public function index() {
        // Check if the user is already logged in
        if ($this->session->userdata('logged_in')) {
            $user_role = $this->session->userdata('user_role');
            if ($user_role === 'admin') {
                redirect('admin/dashboard');
            } elseif ($user_role === 'user') {
                redirect('users/dashboard');
            }
        }

        // Set the page title
        $data['title'] = "Login";

        // Load the login view if not logged in
        $this->load->view('login', $data);
    }
    

    public function login_process() {
        // Enhanced security checks
        $ip_address = $this->input->ip_address();
        $email = $this->input->post('email');

        // Check if IP is blocked (with error handling)
        try {
            if (method_exists($this->Security_model, 'is_ip_blocked') && $this->Security_model->is_ip_blocked($ip_address)) {
                $this->Security_model->log_security_event(
                    'blocked_ip_login_attempt',
                    'high',
                    null,
                    $email,
                    'Blocked IP attempted login'
                );
                echo json_encode(['status' => 'error', 'message' => 'Access denied. Your IP has been blocked.']);
                return;
            }
        } catch (Exception $e) {
            // Log error but continue with login process
            log_message('error', 'Security model error: ' . $e->getMessage());
        }

        // Check if account is locked (with error handling)
        try {
            if ($email && method_exists($this->Security_model, 'is_account_locked') && $this->Security_model->is_account_locked($email)) {
                $this->Security_model->log_security_event(
                    'locked_account_login_attempt',
                    'medium',
                    null,
                    $email,
                    'Attempt to login to locked account'
                );
                echo json_encode(['status' => 'error', 'message' => 'Account is temporarily locked due to multiple failed attempts.']);
                return;
            }
        } catch (Exception $e) {
            // Log error but continue with login process
            log_message('error', 'Security model error: ' . $e->getMessage());
        }

        // Check honeypot field (bot detection)
        $honeypot_field = $this->input->post('website'); // Common honeypot field name
        if (!empty($honeypot_field)) {
            $this->Security_model->log_security_event(
                'bot_detected_honeypot',
                'high',
                null,
                $email,
                'Bot detected via honeypot field'
            );
            // Block IP immediately for bot behavior
            $this->Security_model->block_ip($ip_address, 60, 'Bot detected via honeypot');
            echo json_encode(['status' => 'error', 'message' => 'Invalid request.']);
            return;
        }

        // Verify JavaScript challenge (bot detection) - Only enforce for suspicious activity
        $js_challenge_id = $this->input->post('js_challenge_id');
        $failed_attempts = $email ? $this->Security_model->get_failed_attempts($email, 60) : 0;
        $ip_failed_attempts = $this->Security_model->get_ip_failed_attempts($ip_address, 60);

        // Only require JS challenge if there have been previous failed attempts
        if (($failed_attempts > 2 || $ip_failed_attempts > 5) && $js_challenge_id && !$this->advanced_captcha->verify_js_challenge($js_challenge_id)) {
            $this->Security_model->log_security_event(
                'bot_detected_js_challenge',
                'high',
                null,
                $email,
                'Failed JavaScript challenge verification'
            );
            echo json_encode(['status' => 'error', 'message' => 'Security verification failed. Please refresh the page and try again.']);
            return;
        }

        // Check if CAPTCHA is required
        $captcha_required = $this->Security_model->is_captcha_required($email, $ip_address);
        if ($captcha_required) {
            $captcha_answer = $this->input->post('captcha_answer');
            if (!$captcha_answer || !$this->advanced_captcha->verify_captcha($captcha_answer)) {
                $this->Security_model->log_security_event(
                    'captcha_verification_failed',
                    'medium',
                    null,
                    $email,
                    'CAPTCHA verification failed'
                );
                echo json_encode([
                    'status' => 'captcha_required',
                    'message' => 'Please solve the CAPTCHA to continue.',
                    'captcha' => $this->advanced_captcha->generate_math_captcha()
                ]);
                return;
            }
        }

        // Set form validation rules with enhanced security
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email|max_length[100]');
        $this->form_validation->set_rules('password', 'Password', 'required|max_length[255]');

        if ($this->form_validation->run() === FALSE) {
            $this->Security_model->log_security_event(
                'login_validation_failed',
                'low',
                null,
                $email,
                'Form validation failed: ' . validation_errors()
            );
            $data['title'] = "Login";
            $this->load->view('login', $data);
        } else {
            // Get email and password from POST with additional sanitization
            $email = trim($this->security->xss_clean($this->input->post('email')));
            $password = $this->input->post('password');

            // Generate device fingerprint
            $device_fingerprint = $this->Security_model->generate_device_fingerprint();

            // Call the model to validate the user or admin
            $user = $this->User_model->validate_user($email, $password);

            if ($user) {
                // Log successful login attempt
                $this->Security_model->log_login_attempt($email, true, null, $device_fingerprint);

                // Save device fingerprint
                $this->Security_model->save_device_fingerprint($user['id'], $device_fingerprint);

                // Handle admin users
                if ($user['is_admin']) {
                    // Check if admin has 2FA enabled
                    if ($this->TwoFactor_model->is_2fa_enabled($user['id'])) {
                        // Store admin data temporarily for 2FA verification
                        $temp_session_data = array(
                            'temp_admin_id' => $user['id'],
                            'temp_admin_email' => $user['email'],
                            'temp_admin_username' => $user['username'],
                            '2fa_pending' => TRUE
                        );
                        $this->session->set_userdata($temp_session_data);

                        // Return JSON response for 2FA popup
                        if ($this->input->is_ajax_request()) {
                            echo json_encode(['status' => 'require_2fa']);
                            return;
                        } else {
                            // Redirect to login with 2FA flag
                            $this->session->set_flashdata('require_2fa', true);
                            redirect('login');
                        }
                    } else {
                        // No 2FA required, set session and redirect to admin dashboard
                        $this->_set_user_session($user);
                        $this->_redirect_to_dashboard('admin');
                    }
                } else {
                    // Handle regular users - direct login without KYC checks
                    $this->_set_user_session($user);
                    $this->_redirect_to_dashboard('user');
                }
            } else {
                // Log failed login attempt
                $this->Security_model->log_login_attempt($email, false, 'Invalid credentials', $device_fingerprint);

                // Check failed attempts and implement progressive security measures
                $failed_attempts = $this->Security_model->get_failed_attempts($email, 30);
                $ip_failed_attempts = $this->Security_model->get_ip_failed_attempts($ip_address, 60);

                // Progressive account lockout
                $max_attempts = (int)$this->Security_model->get_security_setting('login_max_attempts', 5);
                $lockout_duration = (int)$this->Security_model->get_security_setting('login_lockout_duration', 30);

                if ($failed_attempts >= $max_attempts) {
                    $this->Security_model->lock_account($email, $lockout_duration, 'Too many failed login attempts');
                    $message = "Account temporarily locked due to multiple failed attempts. Please try again in {$lockout_duration} minutes.";
                } else {
                    $remaining_attempts = $max_attempts - $failed_attempts;
                    $message = "Invalid email or password. {$remaining_attempts} attempts remaining.";
                }

                // Progressive IP blocking
                $ip_block_threshold = (int)$this->Security_model->get_security_setting('ip_block_threshold', 10);
                $ip_block_duration = (int)$this->Security_model->get_security_setting('ip_block_duration', 60);

                if ($ip_failed_attempts >= $ip_block_threshold) {
                    $this->Security_model->block_ip($ip_address, $ip_block_duration, 'Too many failed login attempts from this IP');
                    $message = 'Too many failed attempts from this IP address. Access temporarily blocked.';
                }

                // Return JSON response for AJAX requests
                if ($this->input->is_ajax_request()) {
                    $response = [
                        'status' => 'error',
                        'message' => $message
                    ];

                    // Add CAPTCHA requirement if needed
                    if ($this->Security_model->is_captcha_required($email, $ip_address)) {
                        $response['captcha_required'] = true;
                        $response['captcha'] = $this->advanced_captcha->generate_math_captcha();
                    }

                    echo json_encode($response);
                    return;
                }

                // Set flash message for invalid login
                $this->session->set_flashdata('error', $message);
                // Redirect back to the login page
                redirect('login');
            }
        }
    }

    /**
     * Verify 2FA code for admin login
     */
    public function verify_2fa() {
        // Check if this is an AJAX request
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        // Check if 2FA is pending
        if (!$this->session->userdata('2fa_pending')) {
            echo json_encode(['status' => 'error', 'message' => 'No 2FA verification pending.']);
            return;
        }

        // Get the 2FA code from POST
        $code = $this->input->post('code');
        if (empty($code)) {
            echo json_encode(['status' => 'error', 'message' => 'Please enter the 6-digit code.']);
            return;
        }

        // Validate code format (6 digits)
        if (!preg_match('/^\d{6}$/', $code)) {
            echo json_encode(['status' => 'error', 'message' => 'Code must be 6 digits.']);
            return;
        }

        $admin_id = $this->session->userdata('temp_admin_id');

        // Check for rate limiting (max 5 attempts per hour)
        $failed_attempts = $this->TwoFactor_model->get_failed_attempts($admin_id);
        if ($failed_attempts >= 5) {
            echo json_encode(['status' => 'error', 'message' => 'Too many failed attempts. Please try again after 1 hour.']);
            return;
        }

        // Get admin's 2FA secret
        $secret = $this->TwoFactor_model->get_2fa_secret($admin_id);
        if (!$secret) {
            echo json_encode(['status' => 'error', 'message' => '2FA not properly configured.']);
            return;
        }

        // Verify the code
        if ($this->google2fa_lib->verifyKey($secret, $code)) {
            // Log successful attempt
            $this->TwoFactor_model->log_2fa_attempt($admin_id, true);

            // Complete the login process
            $session_data = array(
                'logged_in'  => TRUE,
                'user_role'  => 'admin',
                'email'      => $this->session->userdata('temp_admin_email'),
                'username'   => $this->session->userdata('temp_admin_username'),
                'user_id'    => $admin_id
            );

            // Clear temporary session data
            $this->session->unset_userdata(['temp_admin_id', 'temp_admin_email', 'temp_admin_username', '2fa_pending']);

            // Set new session data
            $this->session->set_userdata($session_data);

            echo json_encode(['status' => 'success', 'redirect' => base_url('admin/dashboard')]);
        } else {
            // Log failed attempt
            $this->TwoFactor_model->log_2fa_attempt($admin_id, false);

            echo json_encode(['status' => 'error', 'message' => 'Invalid code. Please try again.']);
        }
    }

    /**
     * Cancel 2FA verification and clear temporary session data
     */
    public function cancel_2fa() {
        // Clear temporary session data
        $this->session->unset_userdata(['temp_admin_id', 'temp_admin_email', 'temp_admin_username', '2fa_pending']);

        if ($this->input->is_ajax_request()) {
            echo json_encode(['status' => 'success']);
        } else {
            redirect('login');
        }
    }

    public function logout() {
        // Set flash message BEFORE destroying the session
        $this->session->set_flashdata('logout_message', 'You have successfully logged out.');

        // Clear all session data first
        $this->session->unset_userdata(array(
            'logged_in',
            'user_id',
            'username',
            'first_name',
            'last_name',
            'email',
            'user_role',
            'profile_picture',
            'admin_id',
            'admin_email',
            'admin_username',
            'admin_role',
            'permissions'
        ));

        // Destroy the session completely
        $this->session->sess_destroy();

        // Clear session cookie manually for complete cleanup
        if (isset($_COOKIE[session_name()])) {
            setcookie(session_name(), '', time() - 3600, '/');
        }

        // Clear CodeIgniter session cookie
        $cookie_name = $this->config->item('sess_cookie_name');
        if (isset($_COOKIE[$cookie_name])) {
            setcookie($cookie_name, '', time() - 3600, '/');
        }

        // Redirect to login page
        redirect('login');
    }

    /**
     * Set user session data consistently
     */
    private function _set_user_session($user) {
        $session_data = array(
            'logged_in'      => TRUE,
            'user_id'        => $user['id'],
            'id'             => $user['id'], // For backward compatibility
            'email'          => $user['email'],
            'username'       => $user['username'],
            'first_name'     => $user['first_name'],
            'last_name'      => $user['last_name'],
            'phone'          => $user['phone'],
            'profile_picture'=> $user['profile_picture'],
            'user_role'      => $user['is_admin'] ? 'admin' : 'user'
        );

        $this->session->set_userdata($session_data);
    }

    /**
     * Redirect to appropriate dashboard
     */
    private function _redirect_to_dashboard($role) {
        if ($role === 'admin') {
            $redirect_url = base_url('admin/dashboard');
        } else {
            $redirect_url = base_url('users/dashboard');
        }

        if ($this->input->is_ajax_request()) {
            echo json_encode(['status' => 'success', 'redirect' => $redirect_url]);
            return;
        } else {
            redirect($redirect_url);
        }
    }
}
