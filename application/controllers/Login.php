<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Login extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->library('session');
        $this->load->library('form_validation');
        $this->load->library('Google2fa_lib');
        $this->load->library('Turnstile_lib');
        $this->load->model('User_model');
        $this->load->model('TwoFactor_model');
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

        // Check for remember me token for admin auto-login
        $admin_remember_token = $this->TwoFactor_model->get_remember_token_from_cookie();
        if ($admin_remember_token) {
            $token_data = $this->TwoFactor_model->validate_remember_token($admin_remember_token);
            if ($token_data) {
                // Valid admin remember token found, auto-login admin
                $user_data = array(
                    'id' => $token_data['admin_id'],
                    'email' => $token_data['email'],
                    'username' => $token_data['username'],
                    'is_admin' => true
                );
                $this->_set_user_session($user_data);
                redirect('admin/dashboard');
            } else {
                // Invalid admin token, clean up cookie
                $this->TwoFactor_model->delete_remember_cookie();
            }
        }

        // Check for remember me token for user auto-login
        $user_remember_token = $this->TwoFactor_model->get_user_remember_token_from_cookie();
        if ($user_remember_token) {
            $token_data = $this->TwoFactor_model->validate_user_remember_token($user_remember_token);
            if ($token_data) {
                // Valid user remember token found, auto-login user
                $user_data = array(
                    'id' => $token_data['user_id'],
                    'email' => $token_data['email'],
                    'first_name' => $token_data['first_name'],
                    'last_name' => $token_data['last_name'],
                    'is_admin' => false
                );
                $this->_set_user_session($user_data);
                redirect('users/dashboard');
            } else {
                // Invalid user token, clean up cookie
                $this->TwoFactor_model->delete_user_remember_cookie();
            }
        }

        // Set the page title and Turnstile configuration
        $data['title'] = "Login";
        $data['turnstile_site_key'] = $this->turnstile_lib->get_site_key();
        $data['turnstile_theme'] = $this->turnstile_lib->get_theme();
        $data['turnstile_size'] = $this->turnstile_lib->get_size();
        $data['turnstile_mode'] = $this->turnstile_lib->get_mode();
        $data['turnstile_testing'] = $this->turnstile_lib->is_testing_mode();

        // Load the login view if not logged in
        $this->load->view('login', $data);
    }
    

    public function login_process() {
        // Verify Turnstile token first
        if ($this->turnstile_lib->is_required()) {
            $turnstile_token = $this->input->post('cf-turnstile-response');

            if (empty($turnstile_token)) {
                if ($this->input->is_ajax_request()) {
                    echo json_encode([
                        'status' => 'error',
                        'message' => 'Please complete the security verification.'
                    ]);
                    return;
                } else {
                    $this->session->set_flashdata('error', 'Please complete the security verification.');
                    redirect('login');
                    return;
                }
            }

            // Verify the Turnstile token
            $verification_result = $this->turnstile_lib->verify($turnstile_token);

            if (!$verification_result['success']) {
                $error_message = 'Security verification failed: ' . $verification_result['message'];

                if ($this->input->is_ajax_request()) {
                    echo json_encode([
                        'status' => 'error',
                        'message' => $error_message
                    ]);
                    return;
                } else {
                    $this->session->set_flashdata('error', $error_message);
                    redirect('login');
                    return;
                }
            }
        }

        // Set form validation rules
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email');
        $this->form_validation->set_rules('password', 'Password', 'required');

        if ($this->form_validation->run() === FALSE) {
            if ($this->input->is_ajax_request()) {
                echo json_encode([
                    'status' => 'error',
                    'message' => 'Please fill in all required fields correctly.'
                ]);
                return;
            } else {
                $data['title'] = "Login";
                $this->load->view('login', $data);
            }
        } else {
            // Get email and password from POST
            $email = $this->input->post('email');
            $password = $this->input->post('password');

            // Call the model to validate the user or admin
            $user = $this->User_model->validate_user($email, $password);

            if ($user) {
                // Handle admin users
                if ($user['is_admin']) {
                    // Check if admin has 2FA enabled
                    if ($this->TwoFactor_model->is_2fa_enabled($user['id'])) {
                        // Check for valid remember me token
                        $remember_token = $this->TwoFactor_model->get_remember_token_from_cookie();
                        if ($remember_token) {
                            $token_data = $this->TwoFactor_model->validate_remember_token($remember_token);
                            if ($token_data && $token_data['admin_id'] == $user['id']) {
                                // Valid remember token found, skip 2FA
                                $this->_set_user_session($user);
                                $this->_redirect_to_dashboard('admin');
                                return;
                            } else {
                                // Invalid token, clean up cookie
                                $this->TwoFactor_model->delete_remember_cookie();
                            }
                        }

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

                    // Handle remember me for regular users
                    $remember_me = $this->input->post('remember_me') === '1';
                    if ($remember_me) {
                        // Create remember me token for user (30 days)
                        $remember_token = $this->TwoFactor_model->create_user_remember_token($user['id'], 30);
                        if ($remember_token) {
                            // Set remember me cookie for user
                            $this->TwoFactor_model->set_user_remember_cookie($remember_token, 30);
                        }
                    }

                    $this->_redirect_to_dashboard('user');
                }
            } else {
                // Set flash message for invalid login
                $this->session->set_flashdata('error', 'Invalid email or password.');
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

        // Get the 2FA code and remember me option from POST
        $code = $this->input->post('code');
        $remember_me = $this->input->post('remember_me') === '1';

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

            // Handle remember me option
            if ($remember_me) {
                // Create remember me token (30 days)
                $remember_token = $this->TwoFactor_model->create_remember_token($admin_id, 30);
                if ($remember_token) {
                    // Set remember me cookie
                    $this->TwoFactor_model->set_remember_cookie($remember_token, 30);
                }
            }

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
        // Clear admin remember me token if exists
        $admin_remember_token = $this->TwoFactor_model->get_remember_token_from_cookie();
        if ($admin_remember_token) {
            $this->TwoFactor_model->delete_remember_token($admin_remember_token);
            $this->TwoFactor_model->delete_remember_cookie();
        }

        // Clear user remember me token if exists
        $user_remember_token = $this->TwoFactor_model->get_user_remember_token_from_cookie();
        if ($user_remember_token) {
            $this->TwoFactor_model->delete_user_remember_token($user_remember_token);
            $this->TwoFactor_model->delete_user_remember_cookie();
        }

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
            'username'       => $user['username'] ?? '',
            'first_name'     => $user['first_name'] ?? '',
            'last_name'      => $user['last_name'] ?? '',
            'phone'          => $user['phone'] ?? '',
            'profile_picture'=> $user['profile_picture'] ?? '',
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
