<?php
defined('BASEPATH') or exit('No direct script access allowed');

class ForgotPassword extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model('PasswordReset_model');
        $this->load->model('Settings_model');
        $this->load->library('form_validation');
        $this->load->helper('url');
        $this->load->helper('form');
        $this->load->helper('mail');
    }

    /**
     * Display forgot password form
     */
    public function index()
    {
        $data['title'] = 'Forgot Password';
        $this->load->view('forgot_password', $data);
    }

    /**
     * Process email and send OTP
     */
    public function send_otp()
    {
        // Set validation rules
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email');

        if ($this->form_validation->run() === FALSE) {
            // Validation failed, show form again with errors
            $data['title'] = 'Forgot Password';
            $this->load->view('forgot_password', $data);
        } else {
            // Get email from POST
            $email = $this->input->post('email');

            // Check if email exists in database
            if (!$this->PasswordReset_model->email_exists($email)) {
                // Email not found, show error
                $this->session->set_flashdata('error', 'Email address not found in our records.');
                redirect('forgotpassword');
                return;
            }

            // Generate OTP
            $otp = $this->PasswordReset_model->generate_otp();

            // Store OTP in database
            $stored = $this->PasswordReset_model->store_otp($email, $otp);

            if ($stored) {
                // Send OTP via email
                $email_result = $this->send_otp_email($email, $otp);

                if ($email_result['success']) {
                    // Store email in session for next steps
                    $this->session->set_userdata('reset_email', $email);

                    // Redirect to OTP verification page
                    redirect('forgotpassword/verify');
                } else {
                    // Failed to send email
                    $this->session->set_flashdata('error', 'Failed to send the mail. Please try again later.');
                    redirect('forgotpassword');
                }
            } else {
                // Failed to store OTP
                $this->session->set_flashdata('error', 'An error occurred. Please try again later.');
                redirect('forgotpassword');
            }
        }
    }

    /**
     * Display OTP verification form
     */
    public function verify()
    {
        // Check if email is in session
        if (!$this->session->userdata('reset_email')) {
            redirect('forgotpassword');
            return;
        }

        $data['title'] = 'Verify OTP';
        $this->load->view('verify_otp', $data);
    }

    /**
     * Process OTP verification
     */
    public function verify_otp()
    {
        // Check if email is in session
        if (!$this->session->userdata('reset_email')) {
            redirect('forgotpassword');
            return;
        }

        // Set validation rules
        $this->form_validation->set_rules('otp', 'OTP', 'required|numeric|exact_length[6]');

        if ($this->form_validation->run() === FALSE) {
            // Validation failed, show form again with errors
            $data['title'] = 'Verify OTP';
            $this->load->view('verify_otp', $data);
        } else {
            // Get email from session and OTP from POST
            $email = $this->session->userdata('reset_email');
            $otp = $this->input->post('otp');

            // Validate OTP
            if ($this->PasswordReset_model->validate_otp($email, $otp)) {
                // OTP is valid, redirect to reset password page
                $this->session->set_userdata('otp_verified', true);
                redirect('forgotpassword/reset');
            } else {
                // Invalid OTP
                $this->session->set_flashdata('error', 'Invalid or expired OTP. Please try again.');
                redirect('forgotpassword/verify');
            }
        }
    }

    /**
     * Display reset password form
     */
    public function reset()
    {
        // Check if email is in session and OTP is verified
        if (!$this->session->userdata('reset_email') || !$this->session->userdata('otp_verified')) {
            redirect('forgotpassword');
            return;
        }

        $data['title'] = 'Reset Password';
        $this->load->view('reset_password', $data);
    }

    /**
     * Process password reset
     */
    public function update_password()
    {
        // Check if email is in session and OTP is verified
        if (!$this->session->userdata('reset_email') || !$this->session->userdata('otp_verified')) {
            redirect('forgotpassword');
            return;
        }

        // Set validation rules
        $this->form_validation->set_rules('password', 'Password', 'required|min_length[8]|max_length[20]|regex_match[/^(?=.*[A-Z])(?=.*\d).+$/]');
        $this->form_validation->set_rules('confirm_password', 'Confirm Password', 'required|matches[password]');

        if ($this->form_validation->run() === FALSE) {
            // Validation failed, show form again with errors
            $data['title'] = 'Reset Password';
            $this->load->view('reset_password', $data);
        } else {
            // Get email from session and password from POST
            $email = $this->session->userdata('reset_email');
            $password = password_hash($this->input->post('password'), PASSWORD_BCRYPT);

            // Update password in database
            if ($this->PasswordReset_model->update_password($email, $password)) {
                // Delete used OTP
                $this->PasswordReset_model->delete_otp($email);

                // Clear session data
                $this->session->unset_userdata('reset_email');
                $this->session->unset_userdata('otp_verified');

                // Show success message and redirect to login
                $this->session->set_flashdata('success', 'Password has been reset successfully. You can now login with your new password.');
                redirect('login');
            } else {
                // Failed to update password
                $this->session->set_flashdata('error', 'Failed to update password. Please try again.');
                redirect('forgotpassword/reset');
            }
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
            'Password Reset OTP',
            'emails/password_reset_email',
            $data,
            'ArKnox'
        );
    }
}
