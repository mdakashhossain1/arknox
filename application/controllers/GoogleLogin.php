<?php
defined('BASEPATH') or exit('No direct script access allowed');

require_once APPPATH . '/third_party/vendor/autoload.php';

class GoogleLogin extends CI_Controller
{

    private $client_id;
    private $client_secret;
    private $redirect_uri;

    public function __construct()
    {
        parent::__construct();

        // Load necessary libraries and helpers
        $this->load->library('session');
        $this->load->model('User_model');
        $this->load->model('Settings_model'); // Load Settings model for settings
        $this->load->helper(['string', 'mail']); // For random number generation and email

        // Get Google OAuth credentials from database
        $google_settings = $this->Settings_model->get_google_oauth_settings();

        // Set Google OAuth credentials
        if (!empty($google_settings['client_id']) && !empty($google_settings['client_secret'])) {
            // Use credentials from database
            $this->client_id = $google_settings['client_id'];
            $this->client_secret = $google_settings['client_secret'];
        } else {

            $this->client_id = '120680254739-6948q70tb28g537p0bjmaken84qbvqk6.apps.googleusercontent.com';
            $this->client_secret = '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';

            // Log warning if using default credentials
            log_message('warning', 'Using default Google OAuth credentials. Please configure in admin settings.');
        }

        $this->redirect_uri = base_url('googlelogin/callback'); // Dynamic URL for callback
    }

    /**
     * Initiates Google login by redirecting to the Google authentication URL
     */
    public function login()
    {
        $client = new Google_Client();
        $client->setClientId($this->client_id);
        $client->setClientSecret($this->client_secret);
        $client->setRedirectUri($this->redirect_uri);
        $client->addScope("email");
        $client->addScope("profile");

        $auth_url = $client->createAuthUrl();
        log_message('debug', 'Google Auth URL: ' . $auth_url);
        redirect($auth_url);
    }

    /**
     * Handles the callback from Google after authentication
     */
    public function callback()
    {
        $client = new Google_Client();
        $client->setClientId($this->client_id);
        $client->setClientSecret($this->client_secret);
        $client->setRedirectUri($this->redirect_uri);

        // Check if the authorization code is present
        if (isset($_GET['code'])) {
            log_message('debug', 'Authorization code received: ' . $_GET['code']);
            try {
                $token = $client->fetchAccessTokenWithAuthCode($_GET['code']);
                log_message('debug', 'Token response: ' . json_encode($token));

                if (!isset($token["error"])) {
                    $client->setAccessToken($token['access_token']);

                    // Get user info from Google
                    $google_service = new Google_Service_Oauth2($client);
                    $data = $google_service->userinfo->get();
                    log_message('debug', 'Google user data: ' . json_encode($data));

                    // Generate a unique username in the format 'akashhossain1244'
                    $base_username = strtolower($data['given_name'] . $data['family_name']);
                    $unique_username = $this->generate_unique_username($base_username);
                    log_message('debug', 'Generated unique username: ' . $unique_username);

                    // Prepare user data compatible with existing model
                    $user_data = array(
                        'oauth_uid' => $data['id'],
                        'first_name' => html_escape($data['given_name']),
                        'last_name' => html_escape($data['family_name']),
                        'email' => html_escape($data['email']),
                        'username' => $unique_username // Add generated username
                    );

                    // Check if user already exists before inserting/updating
                    $existing_user = $this->User_model->get_user_by_oauth_uid($user_data['oauth_uid']);
                    $is_new_user = empty($existing_user);

                    // Check or insert user using the existing check_google_user method
                    $user = $this->User_model->check_google_user($user_data);
                    log_message('debug', 'User check result: ' . json_encode($user));
                    log_message('debug', 'Is new user: ' . ($is_new_user ? 'Yes' : 'No'));

                    if ($user) {
                        // Set session data with all required fields
                        $session_data = array(
                            'logged_in' => TRUE,
                            'user_role' => 'user', // Default to user
                            'email' => $user['email'],
                            'id' => $user['id'],
                            'user_id' => $user['id'], // For backward compatibility
                            'first_name' => $user['first_name'],
                            'last_name' => $user['last_name'],
                            'username' => $user['username'] ?? '',
                            'phone' => $user['phone'] ?? '',
                            'profile_picture' => $user['profile_picture'] ?? ''
                        );
                        $this->session->set_userdata($session_data);
                        log_message('debug', 'Session set: ' . json_encode($session_data));

                        // Send welcome email for new users
                        if ($is_new_user) {
                            log_message('debug', 'Sending welcome email to new user: ' . $user['email']);
                            $email_sent = $this->send_welcome_email($user['email'], $user['first_name']);
                            log_message('debug', 'Welcome email sent: ' . ($email_sent ? 'Success' : 'Failed'));
                        }

                        redirect('users/dashboard');
                    } else {
                        log_message('error', 'User not found or failed to insert: ' . json_encode($user_data));
                        $this->session->set_flashdata('error', 'Failed to process Google login.');
                        redirect('login');
                    }
                } else {
                    log_message('error', 'Token fetch error: ' . json_encode($token));
                    $this->session->set_flashdata('error', 'Google login failed: Invalid token.');
                    redirect('login');
                }
            } catch (Exception $e) {
                log_message('error', 'Google login exception: ' . $e->getMessage());
                $this->session->set_flashdata('error', 'Google login failed: ' . $e->getMessage());
                redirect('login');
            }
        } else {
            log_message('error', 'No authorization code received.');
            $this->session->set_flashdata('error', 'Google login cancelled or failed.');
            redirect('login');
        }
    }

    /**
     * Generates a unique username in the format 'akashhossain1244'
     */
    private function generate_unique_username($base_username)
    {
        do {
            // Generate a random 4-digit number (1000 to 9999)
            $random_digits = rand(1000, 9999);
            $username = $base_username . $random_digits;
            $exists = $this->User_model->is_user_exists('username', $username);
        } while ($exists);

        return $username;
    }

    /**
     * Sends welcome email to new users
     *
     * @param string $to_email Recipient email address
     * @param string $first_name Recipient first name
     * @return bool Success status
     */
    private function send_welcome_email($to_email, $first_name)
    {
        log_message('debug', 'Preparing to send welcome email to: ' . $to_email);

        // Prepare data for the email template
        $data = ['first_name' => $first_name];

        try {
            // Load the parser library
            $this->load->library('parser');

            // Check if template file exists
            $template_path = APPPATH . 'views/emails/welcome_email.php';
            if (!file_exists($template_path)) {
                log_message('error', 'Email template not found: ' . $template_path);
                return false;
            }

            // Parse the template
            $message = $this->parser->parse('emails/welcome_email', $data, true);

            if (empty($message)) {
                log_message('error', 'Empty message after parsing welcome email template');
                return false;
            }

            log_message('debug', 'Welcome email template parsed successfully, sending to: ' . $to_email);

            // Try to send using the helper function first
            $result = send_template_mail(
                $to_email,
                'Welcome to ArKnox',
                'emails/welcome_email',
                $data,
                'ArKnox'
            );

            // If that fails, try the direct PHP mail() function
            if (!$result) {
                log_message('warning', 'Helper mail function failed, trying direct mail() for: ' . $to_email);

                // Set headers
                $headers = "MIME-Version: 1.0\r\n";
                $headers .= "Content-type:text/html;charset=UTF-8\r\n";
                $headers .= "From: ArKnox <noreply@arknox.in>\r\n";
                $headers .= "Reply-To: No Reply <noreply@arknox.in>\r\n";
                $headers .= "X-Auto-Response-Suppress: All\r\n";
                $headers .= "Auto-Submitted: auto-generated\r\n";

                // Try to send the email using PHP's mail() function
                $result = @mail($to_email, 'Welcome to ArKnox', $message, $headers);
            }

            if ($result) {
                log_message('info', 'Welcome email successfully sent to: ' . $to_email);
            } else {
                log_message('error', 'All attempts to send welcome email failed for: ' . $to_email);
            }

            return $result;
        } catch (Exception $e) {
            log_message('error', 'Exception in send_welcome_email: ' . $e->getMessage());
            return false;
        }
    }
}