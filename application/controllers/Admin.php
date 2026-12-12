<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Admin extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        if (!$this->session->userdata('logged_in') || $this->session->userdata('user_role') != 'admin') {
            redirect('login');
        }
        $this->load->model('User_model');
        $this->load->model('Admin_model');
        $this->load->model('TwoFactor_model');
        $this->load->model('ProjectOrderModel');
        $this->load->model('Faq_model');
        $this->load->model('Settings_model');
        $this->load->model('Cron_model');
        $this->load->model('Portfolio_model');
        $this->load->model('Blog_model');
        $this->load->model('Store_model');
        $this->load->library('upload');
        $this->load->library('Google2fa_lib');
        $this->load->helper(['url', 'mail', 'text']);


    }

    // ----------------- users ----------------

    public function users()
    {
        // Fetch data from the model
        $data['users'] = $this->User_model->get_all_users();
        $data['title'] = 'All users';
        $this->load->view('admin/users', $data);
    }

    // ----------------- get user details for editing ----------------
    public function get_user_details($id)
    {
        $user = $this->User_model->get_user_by_id_full($id);
        if ($user) {
            echo json_encode(['status' => 'success', 'user' => $user]);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'User not found']);
        }
    }

    // ----------------- update user ----------------
    public function update_user($id)
    {
        $data = [];

        // Get form data
        if ($this->input->post('first_name')) {
            $data['first_name'] = $this->input->post('first_name');
        }
        if ($this->input->post('last_name')) {
            $data['last_name'] = $this->input->post('last_name');
        }
        if ($this->input->post('username')) {
            $data['username'] = $this->input->post('username');
        }
        if ($this->input->post('email')) {
            $data['email'] = $this->input->post('email');
        }
        if ($this->input->post('phone')) {
            $data['phone'] = $this->input->post('phone');
        }
        if ($this->input->post('alternate_phone')) {
            $data['alternate_phone'] = $this->input->post('alternate_phone');
        }
        if ($this->input->post('address')) {
            $data['address'] = $this->input->post('address');
        }
        if ($this->input->post('gender')) {
            $data['gender'] = $this->input->post('gender');
        }
        if ($this->input->post('dob')) {
            $data['dob'] = $this->input->post('dob');
        }
        if ($this->input->post('citizenship')) {
            $data['citizenship'] = $this->input->post('citizenship');
        }

        // Handle profile_locked checkbox (will be '1' if checked, null if unchecked)
        if ($this->input->post('profile_locked') == '1') {
            $data['profile_locked'] = 1;
        } else {
            $data['profile_locked'] = 0;
        }

        // Get current user data for file management
        $current_user = $this->User_model->get_user_by_id_full($id);

        // Handle file removals first
        if ($this->input->post('remove_profile_picture') == '1') {
            if (!empty($current_user['profile_picture'])) {
                $old_profile = './uploads/profile_pictures/' . $current_user['profile_picture'];
                if (file_exists($old_profile)) {
                    unlink($old_profile);
                }
            }
            $data['profile_picture'] = null;
        }

        if ($this->input->post('remove_kyc_document') == '1') {
            if (!empty($current_user['kyc_document'])) {
                $old_kyc = './uploads/kyc_documents/' . $current_user['kyc_document'];
                if (file_exists($old_kyc)) {
                    unlink($old_kyc);
                }
            }
            $data['kyc_document'] = null;
        }

        // Handle KYC document upload (only if not being removed and new file is provided)
        if (!empty($_FILES['kyc_document']['name']) && $this->input->post('remove_kyc_document') != '1') {
            $config['upload_path'] = './uploads/kyc_documents/';
            $config['allowed_types'] = 'pdf|jpg|jpeg|png|doc|docx';
            $config['max_size'] = 5120; // 5MB
            $config['file_name'] = 'kyc_' . $id . '_' . time();

            $this->upload->initialize($config);

            if ($this->upload->do_upload('kyc_document')) {
                // Delete old KYC document if exists (and not already deleted by removal)
                if (!empty($current_user['kyc_document'])) {
                    $old_kyc = './uploads/kyc_documents/' . $current_user['kyc_document'];
                    if (file_exists($old_kyc)) {
                        unlink($old_kyc);
                    }
                }

                $uploadData = $this->upload->data();
                $data['kyc_document'] = $uploadData['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => 'KYC document upload failed: ' . $this->upload->display_errors()]);
                return;
            }
        }

        // Handle profile picture upload (only if not being removed and new file is provided)
        if (!empty($_FILES['profile_picture']['name']) && $this->input->post('remove_profile_picture') != '1') {
            $config['upload_path'] = './uploads/profile_pictures/';
            $config['allowed_types'] = 'jpg|jpeg|png|gif';
            $config['max_size'] = 2048; // 2MB
            $config['file_name'] = 'profile_' . $id . '_' . time();

            $this->upload->initialize($config);

            if ($this->upload->do_upload('profile_picture')) {
                // Delete old profile picture if exists (and not already deleted by removal)
                if (!empty($current_user['profile_picture'])) {
                    $old_profile = './uploads/profile_pictures/' . $current_user['profile_picture'];
                    if (file_exists($old_profile)) {
                        unlink($old_profile);
                    }
                }

                $uploadData = $this->upload->data();
                $data['profile_picture'] = $uploadData['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Profile picture upload failed: ' . $this->upload->display_errors()]);
                return;
            }
        }

        if (!empty($data)) {
            $result = $this->User_model->update_user_by_id($id, $data);
            if ($result) {
                echo json_encode(['status' => 'success', 'message' => 'User updated successfully']);
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Failed to update user']);
            }
        } else {
            echo json_encode(['status' => 'error', 'message' => 'No data to update']);
        }
    }

    // ----------------- delete user ----------------
    public function delete_user($id)
    {
        $result = $this->User_model->delete_user_by_id($id);
        if ($result) {
            echo json_encode(['status' => 'success', 'message' => 'User deleted successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to delete user']);
        }
    }

    // ----------------- delete KYC document ----------------
    public function delete_kyc_document($id)
    {
        // Get current user data
        $current_user = $this->User_model->get_user_by_id_full($id);

        if (!$current_user) {
            echo json_encode(['status' => 'error', 'message' => 'User not found']);
            return;
        }

        // Check if user has a KYC document
        if (empty($current_user['kyc_document'])) {
            echo json_encode(['status' => 'error', 'message' => 'No KYC document found for this user']);
            return;
        }

        // Delete the physical file
        $kyc_file_path = './uploads/kyc_documents/' . $current_user['kyc_document'];
        if (file_exists($kyc_file_path)) {
            if (!unlink($kyc_file_path)) {
                echo json_encode(['status' => 'error', 'message' => 'Failed to delete KYC document file']);
                return;
            }
        }

        // Update database to remove KYC document reference
        $data = ['kyc_document' => null];
        $result = $this->User_model->update_user_by_id($id, $data);

        if ($result) {
            echo json_encode(['status' => 'success', 'message' => 'KYC document deleted successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to update user record']);
        }
    }

    public function start_new_project()
    {
        $data['title'] = 'Start Project';
        $data['projects'] = $this->ProjectOrderModel->getAllProjects();

        // Check if user_id is provided in URL (for direct project start)
        $user_id = $this->input->get('user_id');
        if ($user_id) {
            // Check if the user's profile is complete
            $profile_completion = $this->User_model->check_profile_completion($user_id);
            if (!$profile_completion['is_complete']) {
                $this->session->set_flashdata('error', 'Cannot start project: User profile is incomplete. Missing: ' .
                    implode(', ', array_column($profile_completion['missing_fields'], 'label')));
                redirect('admin/users');
                return;
            }
            $data['selected_user_id'] = $user_id;
        }

        $this->load->view('admin/startnew', $data);
    }

    public function save_project_order()
    {
        $user_id = $this->input->post('user_id');

        // Check if the user's profile is complete before creating project
        if ($user_id) {
            $profile_completion = $this->User_model->check_profile_completion($user_id);
            if (!$profile_completion['is_complete']) {
                echo json_encode([
                    'status' => 'error',
                    'message' => 'Cannot create project: User profile is incomplete. Missing: ' .
                        implode(', ', array_column($profile_completion['missing_fields'], 'label'))
                ]);
                return;
            }
        }

        $projectData = [
            'user_id' => $user_id,
            'project_name' => $this->input->post('project_name'),
            'project_purpose' => $this->input->post('project_purpose'),
            'project_status' => $this->input->post('project_status'),
            'hold_note' => $this->input->post('hold_note'),
            'project_start_date' => $this->input->post('project_start_date'),
            'project_end_date' => $this->input->post('project_end_date'),
            'project_price' => $this->input->post('project_price'),
            'mode_of_payment' => $this->input->post('mode_of_payment'),
            'custom_payment_method' => $this->input->post('custom_payment_method'),
            'payment_structure' => $this->input->post('payment_structure'),
            'gst_applicable' => $this->input->post('gst_applicable') === '0' ? 0 : 1
        ];

        $projectOrderId = $this->ProjectOrderModel->insertProjectOrder($projectData);

        $paymentDates = $this->input->post('payment_dates');
        $lastPaymentDates = $this->input->post('last_payment_dates');
        $paymentStatuses = $this->input->post('payment_status');
        $holdNotes = $this->input->post('hold_notes');
        $userId = $this->input->post('user_id');
        $payment_amounts = $this->input->post('payment_amounts');


        foreach ($paymentDates as $index => $paymentDate) {
            $amount = $payment_amounts[$index] ?? 0;

            // Simplified payment data - amount is stored as entered by admin
            // Tax calculation will be done automatically when user pays
            $paymentData = [
                'project_order_id' => $projectOrderId,
                'payment_date' => $paymentDate,
                'last_payment_date' => $lastPaymentDates[$index],
                'payment_status' => $paymentStatuses[$index],
                'hold_note' => ($paymentStatuses[$index] == 'hold') ? $holdNotes[$index] : null,
                'label' => ($index + 1) . 'st ' . ucfirst($this->input->post('period_type')) . ' Payment',
                'user_id' => $userId,
                'amount' => $amount, // Base amount - 18% tax will be added during payment
                'currency' => 'INR'
            ];

            $this->ProjectOrderModel->insertPaymentPeriod($paymentData);
        }


        // Send project creation notification email
        $this->send_project_creation_email($projectOrderId, $user_id);

        echo json_encode(['status' => 'success']);
    }

    /**
     * Send project creation notification email to user
     *
     * @param int $project_id Project ID
     * @param int $user_id User ID
     * @return bool Success status
     */
    private function send_project_creation_email($project_id, $user_id)
    {
        try {
            // Load required helpers and models
            $this->load->helper('mail');
            $this->load->model('User_model');

            // Get project details
            $project = $this->ProjectOrderModel->getProjectById($project_id);
            if (!$project) {
                log_message('error', 'Project not found for email notification: ' . $project_id);
                return false;
            }

            // Get user details
            $user = $this->User_model->get_user_by_id_full($user_id);
            if (!$user) {
                log_message('error', 'User not found for project email notification: ' . $user_id);
                return false;
            }

            // Get payment periods for this project
            $payment_periods = $this->ProjectOrderModel->get_payment_periods_by_project($project_id);

            // Prepare email data
            $email_data = [
                // User information
                'user_first_name' => $user['first_name'],
                'user_last_name' => $user['last_name'],

                // Project information
                'project_name' => $project['project_name'],
                'project_purpose' => $project['project_purpose'],
                'project_status' => $project['project_status'],
                'project_price' => $project['project_price'],
                'project_start_date' => $project['project_start_date'],
                'project_end_date' => $project['project_end_date'],
                'mode_of_payment' => $project['mode_of_payment'],
                'custom_payment_method' => $project['custom_payment_method'],
                'payment_structure' => $project['payment_structure'],

                // Payment schedule
                'payment_periods' => $payment_periods,

                // Additional data
                'base_url' => base_url(),
                'current_year' => date('Y')
            ];

            // Prepare email subject
            $subject = "New Project Created: {$project['project_name']} - Payment Schedule & Details";

            // Send email using template
            $result = send_template_mail_with_user_feedback(
                $user['email'],
                $subject,
                'emails/project_created_notification',
                $email_data,
                'ArKnox Technology'
            );

            if ($result['success']) {
                log_message('info', "Project creation email sent successfully to {$user['email']} for project ID: {$project_id}");
                return true;
            } else {
                log_message('error', "Failed to send project creation email to {$user['email']} for project ID: {$project_id}. Error: {$result['message']}");
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_project_creation_email: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Test method to send project creation email (for development/testing)
     * Usage: /admin/test_project_email?project_id=X&user_id=Y
     */
    public function test_project_email()
    {
        // Only allow in development environment
        if (ENVIRONMENT !== 'development') {
            show_404();
            return;
        }

        $project_id = $this->input->get('project_id');
        $user_id = $this->input->get('user_id');

        if (!$project_id || !$user_id) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Please provide both project_id and user_id parameters'
            ]);
            return;
        }

        $result = $this->send_project_creation_email($project_id, $user_id);

        echo json_encode([
            'status' => $result ? 'success' : 'error',
            'message' => $result ? 'Email sent successfully' : 'Failed to send email'
        ]);
    }

    /**
     * Email Testing Page - Admin Panel
     */
    public function email_testing()
    {
        $data['title'] = 'Email Template Testing';
        $data['email_templates'] = $this->get_available_email_templates();
        $this->load->view('admin/email_testing', $data);
    }

    /**
     * Test Email Configuration - Simple test email
     */
    public function test_email_config()
    {
        // Validate AJAX request
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        $recipient_email = $this->input->post('recipient_email');

        if (empty($recipient_email) || !filter_var($recipient_email, FILTER_VALIDATE_EMAIL)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Please enter a valid email address.'
            ]);
            return;
        }

        try {
            $this->load->helper('mail');

            // Simple HTML message for testing
            $message = '
            <html>
            <body style="font-family: Arial, sans-serif; padding: 20px;">
                <h2 style="color: #F25C05;">Email Configuration Test</h2>
                <p>This is a test email to verify that your email configuration is working correctly.</p>
                <p><strong>Test Details:</strong></p>
                <ul>
                    <li>Sent from: ArKnox Email Testing System</li>
                    <li>Date: ' . date('Y-m-d H:i:s') . '</li>
                    <li>Server: ' . $_SERVER['SERVER_NAME'] . '</li>
                </ul>
                <p>If you received this email, your email configuration is working properly!</p>
                <hr>
                <p style="color: #666; font-size: 12px;">This is an automated test email from ArKnox Technology.</p>
            </body>
            </html>';

            $result = send_mail($recipient_email, 'Email Configuration Test - ArKnox', $message, 'ArKnox Technology');

            if ($result) {
                echo json_encode([
                    'status' => 'success',
                    'message' => 'Test email sent successfully! Check your inbox.'
                ]);
            } else {
                echo json_encode([
                    'status' => 'error',
                    'message' => 'Failed to send test email. Please check your email configuration.'
                ]);
            }
        } catch (Exception $e) {
            log_message('error', 'Email config test error: ' . $e->getMessage());
            echo json_encode([
                'status' => 'error',
                'message' => 'Error: ' . $e->getMessage()
            ]);
        }
    }

    /**
     * Send Template Test Email - AJAX Handler
     */
    public function send_template_test_email()
    {
        // Validate AJAX request
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        $template = $this->input->post('template');
        $recipient_email = $this->input->post('recipient_email');

        // Validate inputs
        if (empty($template) || empty($recipient_email)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Template and recipient email are required.'
            ]);
            return;
        }

        if (!filter_var($recipient_email, FILTER_VALIDATE_EMAIL)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Please enter a valid email address.'
            ]);
            return;
        }

        // Generate sample data and send email
        try {
            log_message('info', "Email testing: Attempting to send template '{$template}' to '{$recipient_email}'");

            $result = $this->send_sample_email($template, $recipient_email);

            if ($result) {
                log_message('info', "Email testing: Successfully sent template '{$template}' to '{$recipient_email}'");
                echo json_encode([
                    'status' => 'success',
                    'message' => 'Test email sent successfully to ' . $recipient_email
                ]);
            } else {
                log_message('error', "Email testing: Failed to send template '{$template}' to '{$recipient_email}'");
                echo json_encode([
                    'status' => 'error',
                    'message' => 'Failed to send email. Please check your email configuration and logs for details.'
                ]);
            }
        } catch (Exception $e) {
            log_message('error', 'Email testing error: ' . $e->getMessage());
            echo json_encode([
                'status' => 'error',
                'message' => 'An error occurred while sending the email: ' . $e->getMessage()
            ]);
        }
    }

    /**
     * Get available email templates
     */
    private function get_available_email_templates()
    {
        return [
            'project_created_notification' => 'Project Creation Notification',
            'password_reset_email' => 'Password Reset Email',
            'payment_confirmation' => 'Payment Confirmation',
            'birthday_template' => 'Birthday Template',
            'welcome_email' => 'Welcome Email',
            'email_verification_otp' => 'Email Verification OTP',
            'pending_payment_reminder' => 'Pending Payment Reminder',
            'store_purchase_confirmation' => 'Store Purchase Confirmation',
            'account_deletion_otp' => 'Account Deletion OTP',
            'verification_success' => 'Verification Success',
            'admin_profile_completion_notification' => 'Admin Profile Completion Notification',
            'account_deleted_confirmation' => 'Account Deleted Confirmation'
        ];
    }

    /**
     * Send sample email with generated test data
     */
    private function send_sample_email($template, $recipient_email)
    {
        $sample_data = $this->generate_sample_data($template);

        switch ($template) {
            case 'project_created_notification':
                return $this->send_project_creation_test_email($recipient_email, $sample_data);

            case 'password_reset_email':
                return $this->send_password_reset_test_email($recipient_email, $sample_data);

            case 'payment_confirmation':
                return $this->send_payment_confirmation_test_email($recipient_email, $sample_data);

            case 'birthday_template':
                return $this->send_birthday_test_email($recipient_email, $sample_data);

            case 'welcome_email':
                return $this->send_welcome_test_email($recipient_email, $sample_data);

            case 'email_verification_otp':
                return $this->send_verification_otp_test_email($recipient_email, $sample_data);

            case 'pending_payment_reminder':
                return $this->send_payment_reminder_test_email($recipient_email, $sample_data);

            case 'store_purchase_confirmation':
                return $this->send_store_purchase_test_email($recipient_email, $sample_data);

            case 'account_deletion_otp':
                return $this->send_account_deletion_otp_test_email($recipient_email, $sample_data);

            case 'verification_success':
                return $this->send_verification_success_test_email($recipient_email, $sample_data);

            case 'admin_profile_completion_notification':
                return $this->send_admin_profile_completion_test_email($recipient_email, $sample_data);

            case 'account_deleted_confirmation':
                return $this->send_account_deleted_confirmation_test_email($recipient_email, $sample_data);

            default:
                return false;
        }
    }

    /**
     * Generate sample data for email templates
     */
    private function generate_sample_data($template)
    {
        $base_data = [
            'user_first_name' => 'John',
            'user_last_name' => 'Doe',
            'user_email' => 'john.doe@example.com',
            'user_phone' => '+91-9876543210',
            'current_year' => date('Y'),
            'base_url' => base_url()
        ];

        switch ($template) {
            case 'project_created_notification':
                return array_merge($base_data, [
                    'project_name' => 'E-Commerce Website Development',
                    'project_purpose' => 'Complete e-commerce solution with payment gateway integration, user management, and admin panel.',
                    'project_status' => 'active',
                    'project_price' => 50000,
                    'project_start_date' => date('Y-m-d'),
                    'project_end_date' => date('Y-m-d', strtotime('+30 days')),
                    'mode_of_payment' => 'installments',
                    'payment_periods' => [
                        [
                            'payment_label' => '1st Week Payment',
                            'payment_date' => date('Y-m-d', strtotime('+7 days')),
                            'payment_amount' => 15000,
                            'hold_note' => ''
                        ],
                        [
                            'payment_label' => '2nd Week Payment',
                            'payment_date' => date('Y-m-d', strtotime('+14 days')),
                            'payment_amount' => 20000,
                            'hold_note' => ''
                        ],
                        [
                            'payment_label' => 'Final Payment',
                            'payment_date' => date('Y-m-d', strtotime('+30 days')),
                            'payment_amount' => 15000,
                            'hold_note' => ''
                        ]
                    ]
                ]);

            case 'password_reset_email':
                return array_merge($base_data, [
                    'otp' => '123456',
                    'expiry_minutes' => 10
                ]);

            case 'payment_confirmation':
                return array_merge($base_data, [
                    'user_name' => 'John Doe',
                    'transaction_id' => 'TXN' . time(),
                    'amount' => 15000,
                    'currency' => '₹',
                    'base_amount' => 12711.86,
                    'gst_amount' => 2288.14,
                    'payment_date' => date('Y-m-d H:i:s'),
                    'project_name' => 'E-Commerce Website Development',
                    'payment_label' => '1st Week Payment'
                ]);

            case 'birthday_template':
                return array_merge($base_data, [
                    'first_name' => 'John',
                    'last_name' => 'Doe'
                ]);

            case 'welcome_email':
                return array_merge($base_data, [
                    'first_name' => 'John'
                ]);

            case 'email_verification_otp':
                return array_merge($base_data, [
                    'otp' => '654321',
                    'expiry_minutes' => 15
                ]);

            case 'pending_payment_reminder':
                return array_merge($base_data, [
                    'user_name' => 'John Doe',
                    'project_name' => 'E-Commerce Website Development',
                    'payment_label' => '2nd Week Payment',
                    'payment_amount' => 20000,
                    'payment_date' => date('Y-m-d', strtotime('+3 days')),
                    'days_remaining' => 3
                ]);

            case 'store_purchase_confirmation':
                return array_merge($base_data, [
                    'user_name' => 'John Doe',
                    'order_number' => 'ORD-' . date('Ymd') . '-' . strtoupper(substr(md5(time()), 0, 6)),
                    'product_title' => 'Premium Website Template',
                    'product_price' => 2999,
                    'total_amount' => 2999,
                    'payment_method' => 'razorpay',
                    'razorpay_payment_id' => 'pay_' . strtoupper(substr(md5(time()), 0, 14)),
                    'download_link' => base_url('downloads/sample-product.zip')
                ]);

            default:
                return $base_data;
        }
    }

    /**
     * Send project creation test email
     */
    private function send_project_creation_test_email($recipient_email, $data)
    {
        $subject = 'New Project Created: ' . $data['project_name'] . ' - Payment Schedule & Details';

        $this->load->helper('mail');

        log_message('info', "Sending project creation test email to: {$recipient_email}");
        log_message('info', "Template path: emails/project_created_notification");
        log_message('info', "Subject: {$subject}");

        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/project_created_notification',
            $data
        );

        if (is_array($result)) {
            log_message('info', "Email result: " . json_encode($result));
            return isset($result['success']) ? $result['success'] : false;
        }

        log_message('info', "Email result (boolean): " . ($result ? 'true' : 'false'));
        return $result;
    }

    /**
     * Send password reset test email
     */
    private function send_password_reset_test_email($recipient_email, $data)
    {
        $subject = 'Password Reset OTP - ArKnox Technology';

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/password_reset_email',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send payment confirmation test email
     */
    private function send_payment_confirmation_test_email($recipient_email, $data)
    {
        $subject = 'Payment Confirmation - ' . $data['project_name'];

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/payment_confirmation',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send birthday test email
     */
    private function send_birthday_test_email($recipient_email, $data)
    {
        $subject = '🎉 Happy Birthday ' . $data['first_name'] . '! 🎂';

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/birthday_template',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send welcome test email
     */
    private function send_welcome_test_email($recipient_email, $data)
    {
        $subject = 'Welcome to ArKnox Technology - Let\'s Build Something Amazing!';

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/welcome_email',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send verification OTP test email
     */
    private function send_verification_otp_test_email($recipient_email, $data)
    {
        $subject = 'Email Verification OTP - ArKnox Technology';

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/email_verification_otp',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send payment reminder test email
     */
    private function send_payment_reminder_test_email($recipient_email, $data)
    {
        $subject = 'Payment Reminder: ' . $data['payment_label'] . ' - ' . $data['project_name'];

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/pending_payment_reminder',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Send store purchase test email
     */
    private function send_store_purchase_test_email($recipient_email, $data)
    {
        $subject = 'Purchase Confirmation - ' . $data['product_title'] . ' - Order #' . $data['order_number'];

        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback(
            $recipient_email,
            $subject,
            'emails/store_purchase_confirmation',
            $data
        );

        return is_array($result) ? $result['success'] : $result;
    }

    /**
     * Placeholder methods for other email types
     */
    private function send_account_deletion_otp_test_email($recipient_email, $data)
    {
        $subject = 'Account Deletion OTP - ArKnox Technology';
        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback($recipient_email, $subject, 'emails/account_deletion_otp', $data);
        return is_array($result) ? $result['success'] : $result;
    }

    private function send_verification_success_test_email($recipient_email, $data)
    {
        $subject = 'Email Verification Successful - ArKnox Technology';
        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback($recipient_email, $subject, 'emails/verification_success', $data);
        return is_array($result) ? $result['success'] : $result;
    }

    private function send_admin_profile_completion_test_email($recipient_email, $data)
    {
        $subject = 'Admin Profile Completion Notification';
        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback($recipient_email, $subject, 'emails/admin_profile_completion_notification', $data);
        return is_array($result) ? $result['success'] : $result;
    }

    private function send_account_deleted_confirmation_test_email($recipient_email, $data)
    {
        $subject = 'Account Deletion Confirmation - ArKnox Technology';
        $this->load->helper('mail');
        $result = send_template_mail_with_user_feedback($recipient_email, $subject, 'emails/account_deleted_confirmation', $data);
        return is_array($result) ? $result['success'] : $result;
    }

    public function get_user_id_by_username()
    {
        $username = $this->input->get('username');

        $this->load->model('User_model');

        $user = $this->ProjectOrderModel->get_user_by_username($username);

        if ($user) {
            echo json_encode(['status' => 'success', 'user_id' => $user->id]);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'User not found']);
        }
    }



    //------------------ send new message---------------//
    public function view_message()
    {
        // Get the data from query parameters
        $data['username'] = $this->input->get('username');
        $data['email'] = $this->input->get('email');
        $data['name'] = $this->input->get('name');
        $data['id'] = $this->input->get('id');

        // Load the Send Message view and pass the data
        $data['title'] = 'Send Message';
        $this->load->view('admin/view_message', $data);
    }


    // ------------------ update --------------------------------//
    public function get_project($project_id)
    {
        $project = $this->ProjectOrderModel->getProjectById($project_id);
        echo json_encode($project); // Send project data as JSON
    }

    /**
     * Get project with payment periods
     */
    public function get_project_with_payments($projectId)
    {
        $project = $this->ProjectOrderModel->getProjectById($projectId);
        $payment_periods = $this->ProjectOrderModel->get_payment_periods_by_project($projectId);

        $response = [
            'project' => $project,
            'payment_periods' => $payment_periods
        ];

        echo json_encode($response);
    }

    public function update_project_order()
    {
        $projectId = $this->input->post('project_id');
        $projectData = [
            'project_name' => $this->input->post('project_name'),
            'project_purpose' => $this->input->post('project_purpose'),
            'project_status' => $this->input->post('project_status'),
            'hold_note' => $this->input->post('hold_note'),
            'project_start_date' => $this->input->post('project_start_date'),
            'project_end_date' => $this->input->post('project_end_date'),
            'project_price' => $this->input->post('project_price'),
            'mode_of_payment' => $this->input->post('mode_of_payment'),
            'custom_payment_method' => $this->input->post('custom_payment_method'),
            'payment_structure' => $this->input->post('payment_structure'),
            'gst_applicable' => $this->input->post('gst_applicable') === '0' ? 0 : 1,
        ];

        $existingProject = $this->ProjectOrderModel->getProjectById($projectId); // Fetch existing project data

        $this->ProjectOrderModel->updateProjectOrder($projectId, $projectData);
        $this->session->set_flashdata('success', 'Project updated successfully.');
        redirect('admin/start_new_project');
    }

    // -----------------deleted -------------------------------- //

    public function delete_project_order($projectId)
    {
        // Get the project data to find any associated files
        $project = $this->ProjectOrderModel->getProjectById($projectId);

        // Delete the project record from the database
        $this->ProjectOrderModel->deleteProject($projectId);

        echo json_encode(['status' => 'success']);
    }

    // ================= PAYMENT PERIODS MANAGEMENT =================

    /**
     * Add new payment period
     */
    public function add_payment_period()
    {
        $this->output->set_content_type('application/json');

        $amount = $this->input->post('amount');

        $data = [
            'project_order_id' => $this->input->post('project_order_id'),
            'user_id' => $this->input->post('user_id'),
            'payment_date' => $this->input->post('payment_date'),
            'last_payment_date' => $this->input->post('last_payment_date'),
            'payment_status' => $this->input->post('payment_status'),
            'amount' => $amount, // Base amount - 18% tax will be added during payment
            'currency' => $this->input->post('currency') ?: 'INR',
            'hold_note' => $this->input->post('hold_note'),
            'label' => $this->input->post('label')
        ];

        try {
            $this->ProjectOrderModel->insertPaymentPeriod($data);
            echo json_encode([
                'status' => 'success',
                'message' => 'Payment period added successfully. 18% GST will be added automatically during payment.',
                'amount_info' => [
                    'base_amount' => $amount,
                    'tax_rate' => '18%',
                    'total_with_tax' => round($amount * 1.18, 2)
                ]
            ]);
        } catch (Exception $e) {
            echo json_encode(['status' => 'error', 'message' => 'Failed to add payment period: ' . $e->getMessage()]);
        }
    }

    /**
     * Update payment period
     */
    public function update_payment_period()
    {
        $this->output->set_content_type('application/json');

        $period_id = $this->input->post('period_id');
        $amount = $this->input->post('amount');

        $data = [
            'payment_date' => $this->input->post('payment_date'),
            'last_payment_date' => $this->input->post('last_payment_date'),
            'payment_status' => $this->input->post('payment_status'),
            'amount' => $amount, // Base amount - 18% tax will be added during payment
            'currency' => $this->input->post('currency') ?: 'INR',
            'hold_note' => $this->input->post('hold_note'),
            'label' => $this->input->post('label')
        ];

        try {
            $this->ProjectOrderModel->update_payment_period($period_id, $data);
            echo json_encode([
                'status' => 'success',
                'message' => 'Payment period updated successfully. 18% GST will be added automatically during payment.',
                'amount_info' => [
                    'base_amount' => $amount,
                    'tax_rate' => '18%',
                    'total_with_tax' => round($amount * 1.18, 2)
                ]
            ]);
        } catch (Exception $e) {
            echo json_encode(['status' => 'error', 'message' => 'Failed to update payment period: ' . $e->getMessage()]);
        }
    }

    /**
     * Delete payment period
     */
    public function delete_payment_period()
    {
        $this->output->set_content_type('application/json');

        $period_id = $this->input->post('period_id');

        try {
            $this->ProjectOrderModel->delete_payment_period($period_id);
            echo json_encode(['status' => 'success', 'message' => 'Payment period deleted successfully']);
        } catch (Exception $e) {
            echo json_encode(['status' => 'error', 'message' => 'Failed to delete payment period']);
        }
    }

    // ---------------- active project ----------------//
    public function active_projects()
    {
        $data['title'] = 'Active Project';
        $data['projects'] = $this->ProjectOrderModel->get_active_projects();
        $this->load->view('admin/activeprojects', $data);
    }

    // ---------------- completed project ----------------//

    public function competed_projects()
    {
        $data['title'] = 'Competed Project';
        $data['projects'] = $this->ProjectOrderModel->get_completed_projects();
        $this->load->view('admin/competed_projects', $data);
    }

    // ---------------- hold project ----------------//

    public function hold_projects()
    {
        $data['title'] = 'Hold Project';
        $data['projects'] = $this->ProjectOrderModel->get_hold_projects();
        $this->load->view('admin/hold_projects', $data);
    }

    // ------------------ faq ------------------//
    public function faq()
    {
        $data['title'] = 'Faq';
        $data['faqs'] = $this->Faq_model->get_all_faqs();
        $this->load->view('admin/faq', $data);
    }

    public function add_faq()
    {
        $data = [
            'question' => $this->input->post('question'),
            'answer' => $this->input->post('answer')
        ];
        $result = $this->Faq_model->add_faq($data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    public function delete_faq($id)
    {
        $result = $this->Faq_model->delete_faq($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    public function update_faq()
    {
        $id = $this->input->post('id');
        $data = [
            'question' => $this->input->post('question'),
            'answer' => $this->input->post('answer')
        ];
        $result = $this->Faq_model->update_faq($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    // ------------------- testimonials --------------------------------//
    public function testimonials()
    {
        $data['title'] = 'Arknox | testimonials';
        $this->load->model('Testimonial_model');
        $data['testimonials'] = $this->Testimonial_model->get_testimonialss();
        $this->load->view('admin/testimonials', $data);
    }

    public function add_testimonial()
    {
        $data = $this->input->post();
        $this->load->model('Testimonial_model');
        $result = $this->Testimonial_model->add_testimonial($data);
        echo json_encode($result ? ['status' => 'success'] : ['status' => 'error', 'message' => 'Failed to add testimonial']);
    }

    public function update_testimonial()
    {
        $data = $this->input->post();
        $this->load->model('Testimonial_model');
        $result = $this->Testimonial_model->update_testimonial($data);
        echo json_encode($result ? ['status' => 'success'] : ['status' => 'error', 'message' => 'Failed to update testimonial']);
    }

    public function delete_testimonial($id)
    {
        $this->load->model('Testimonial_model');
        $result = $this->Testimonial_model->delete_testimonial($id);
        echo json_encode($result ? ['status' => 'success'] : ['status' => 'error', 'message' => 'Failed to delete testimonial']);
    }

    // ------------------ header --------------------------------//
    public function header()
    {
        $data['title'] = 'Arknox | Header';
        $this->load->model('Head_code_model');
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $this->load->view('admin/header', $data);
    }

    public function save_head_code()
    {
        $head_code = $this->input->post('head_code');
        $this->load->model('Head_code_model');
        $result = $this->Head_code_model->update_head_code($head_code);

        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /// ------------ footer ------------------------//
    public function footer_add()
    {
        $data['title'] = 'Arknox | footer add';
        $this->load->model('Footer_code_model');
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $this->load->view('admin/footeradd', $data);
    }

    public function save_footer_code()
    {
        $footer_code = $this->input->post('footer_code');
        $this->load->model('Footer_code_model');
        $result = $this->Footer_code_model->update_footer_code($footer_code);

        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    //-------------- json --------------------------------//
    public function json_add()
    {
        $data['title'] = 'Arknox | json add';
        $this->load->model('Json_code_model');
        $data['json_code'] = $this->Json_code_model->get_json_code();
        $this->load->view('admin/jsonadd', $data);
    }

    public function save_json_code()
    {
        $json_code = $this->input->post('json_code');
        $this->load->model('Json_code_model');
        $result = $this->Json_code_model->update_json_code($json_code);

        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    // -------------- site map --------------------------------//

    public function sitemap()
    {
        $file_path = FCPATH . 'sitemap.xml';
        $data['sitemap_content'] = file_exists($file_path) ? file_get_contents($file_path) : '';
        $data['title'] = 'Arknox | Sitemap';
        $this->load->view('admin/sitemap', $data);
    }

    public function save_sitemap()
    {
        $sitemap_content = $this->input->post('sitemap_content');

        $file_path = FCPATH . 'sitemap.xml';
        if (file_put_contents($file_path, $sitemap_content) !== false) {
            echo json_encode(['status' => 'success']);
        } else {
            echo json_encode(['status' => 'error']);
        }
    }

    /**
     * Regenerate sitemap with all published blog posts
     */
    public function regenerate_blog_sitemap()
    {
        $this->load->library('sitemap_manager');
        $result = $this->sitemap_manager->regenerate_blog_posts();

        if ($result) {
            echo json_encode(['status' => 'success', 'message' => 'Blog sitemap regenerated successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to regenerate blog sitemap']);
        }
    }

    /**
     * Regenerate sitemap with all active products
     */
    public function regenerate_product_sitemap()
    {
        $this->load->library('sitemap_manager');
        $result = $this->sitemap_manager->regenerate_products();

        if ($result) {
            echo json_encode(['status' => 'success', 'message' => 'Product sitemap regenerated successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to regenerate product sitemap']);
        }
    }

    // -------------- robots txt --------------------------------//
    public function robots()
    {
        // Load the current robots.txt content
        $file_path = FCPATH . 'robots.txt';
        $data['robots_content'] = file_exists($file_path) ? file_get_contents($file_path) : '';

        // Load the view
        $this->load->view('admin/robots', $data);
    }

    public function save_robots()
    {
        $robots_content = $this->input->post('robots_content');

        // Save to robots.txt outside application folder
        $file_path = FCPATH . 'robots.txt';
        if (file_put_contents($file_path, $robots_content) !== false) {
            echo json_encode(['status' => 'success']);
        } else {
            echo json_encode(['status' => 'error']);
        }
    }

    // -------------- see all messages --------------//
    public function see_all_messages()
    {
        $data['title'] = 'Arknox | see all messages';
        $this->load->view('admin/see_all_messages', $data);
    }

    public function get_messages()
    {
        $messages = $this->User_model->get_all_messages();
        echo json_encode($messages);
    }

    /// ------------ delete messages ----------------//

    public function delete_message($id)
    {
        $this->load->model('User_model');
        $result = $this->User_model->delete_message($id);

        if ($result) {
            echo json_encode(['status' => 'success']);
        } else {
            echo json_encode(['status' => 'error']);
        }
    }


    // ------------- update the status ------------//
    public function toggle_message_status($id)
    {
        $newStatus = $this->input->post('status');
        $reply = $this->input->post('reply'); // Get the reply text if available
        $this->load->model('User_model');
        $result = $this->User_model->update_message_status($id, $newStatus, $reply);

        if ($result) {
            echo json_encode(['status' => 'success']);
        } else {
            echo json_encode(['status' => 'error']);
        }
    }
    //---------- get unread messages ----------//
    public function get_unread_messages()
    {
        $this->load->model('User_model');
        $messages = $this->User_model->get_unread_messages();
        echo json_encode($messages);
    }

    // ------------------- see all new messages ----------------//
    public function see_all_new_messages()
    {
        $data['title'] = 'Arknox | see all new messages';
        $this->load->view('admin/see_all_new_messages', $data);
    }

    public function get_new_messages()
    {
        // Fetch messages from the last 1 day (24 hours)
        $messages = $this->User_model->get_messages_from_last_day();
        echo json_encode($messages);
    }

    // ------------------ see all the unseen messages------------//
    public function see_all_unseen_messages()
    {
        $data['title'] = 'Arknox | Unseen messages';
        $this->load->view('admin/see_all_unseen_messages', $data);
    }

    public function get_unseen_messages()
    {
        $messages = $this->User_model->get_unseen_messages();
        echo json_encode($messages);
    }

    // ------------------ get notifications for alerts dropdown ------------//
    public function get_notifications()
    {
        $this->load->model('Admin_model');

        // Get new user registrations in last 24 hours
        $new_users = $this->Admin_model->get_new_user_registrations_24h();

        // Get new product orders in last 24 hours
        $new_orders = $this->Admin_model->get_new_product_orders_24h();

        $notifications = [];

        // Add user registration notifications
        foreach ($new_users as $user) {
            $notifications[] = [
                'type' => 'user_registration',
                'icon' => 'fas fa-user-plus',
                'icon_bg' => 'bg-success',
                'title' => 'New User Registration',
                'message' => $user['first_name'] . ' ' . $user['last_name'] . ' has registered',
                'time' => $user['created_at'],
                'link' => base_url('admin/users')
            ];
        }

        // Add product order notifications
        foreach ($new_orders as $order) {
            $notifications[] = [
                'type' => 'product_order',
                'icon' => 'fas fa-shopping-cart',
                'icon_bg' => 'bg-primary',
                'title' => 'New Product Order',
                'message' => $order['first_name'] . ' ' . $order['last_name'] . ' ordered ' . $order['product_title'],
                'time' => $order['created_at'],
                'link' => base_url('admin/store_orders')
            ];
        }

        // Sort notifications by time (newest first)
        usort($notifications, function($a, $b) {
            return strtotime($b['time']) - strtotime($a['time']);
        });

        // Limit to 5 most recent notifications
        $notifications = array_slice($notifications, 0, 5);

        echo json_encode($notifications);
    }

    // ------------ get the seen messages ---------------//
    public function see_all_seen_messages()
    {
        $data['title'] = 'Arknox | Seen messages';
        $this->load->view('admin/see_all_seen_messages', $data);
    }

    public function get_seen_messages()
    {
        $messages = $this->User_model->get_seen_messages();
        echo json_encode($messages);
    }

    // ---  --------- send the message --------------------------------//
    public function save_message()
    {
        $message = $this->input->post('message', true);
        $user_id = $this->input->post('user_id', true);
        $username = $this->input->post('username', true);
        $email = $this->input->post('email', true);
        $name = $this->input->post('name', true);

        if (!empty($message) && !empty($user_id) && !empty($username) && !empty($email) && !empty($name)) {
            $this->Admin_model->save_message($message, $user_id, $username, $email, $name);
            echo json_encode(['status' => 'success', 'message' => 'Message saved successfully.']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'All fields are required.']);
        }
    }

    // ----------- get all the messages send by admin-------
    public function get_messages_send_by_admin()
    {
        $messages = $this->Admin_model->get_messages_send_by_admin();
        echo json_encode($messages);
    }

    // ------- delete the messages send by admin--------//
    public function delete_message_send_by_admin()
    {
        $this->output->set_content_type('application/json');
        $this->load->model('Admin_model');

        // Retrieve the ID from POST data
        $id = $this->input->post('id');

        // Call the model to delete the message
        $result = $this->Admin_model->delete_message($id);

        // Return the JSON response
        echo json_encode($result);
    }

    //---------------- update the message ------------------//
    public function update_message_send_by_admin()
    {
        $id = $this->input->post('id');
        $message = $this->input->post('message');

        if (empty($message)) {
            $response = ['status' => false, 'message' => 'Message content cannot be empty.'];
            $this->output->set_content_type('application/json')->set_output(json_encode($response));
            return;
        }

        $result = $this->Admin_model->update_message($id, $message);
        $this->output->set_content_type('application/json')->set_output(json_encode($result));
    }

    // ------------------ portfolio projects ----------------//
    public function portfolio_projects()
    {
        $data['title'] = 'Portfolio Projects';
        $data['projects'] = $this->Portfolio_model->get_all_projects();
        $this->load->view('admin/portfolio_projects', $data);
    }

    public function add_portfolio_project()
    {
        $data['title'] = 'Add Portfolio Project';
        $this->load->view('admin/add_portfolio_project', $data);
    }

    public function save_portfolio_project()
    {
        // Check if files were uploaded
        if (!isset($_FILES['project_images']) || empty($_FILES['project_images']['name'][0])) {
            echo json_encode(['status' => 'error', 'message' => 'Please select at least one image']);
            return;
        }

        // Get project data
        $project_data = [
            'title' => $this->input->post('title'),
            'description' => $this->input->post('description'),
            'category' => $this->input->post('category'),
            'project_url' => $this->input->post('project_url'),
            'created_at' => date('Y-m-d H:i:s'),
            'updated_at' => date('Y-m-d H:i:s')
        ];

        // Insert project and get project ID
        $project_id = $this->Portfolio_model->insert_project($project_data);

        if (!$project_id) {
            echo json_encode(['status' => 'error', 'message' => 'Failed to add project']);
            return;
        }

        // Configure upload
        $config = [
            'upload_path' => './uploads/',
            'allowed_types' => 'jpg|jpeg|png|gif',
            'max_size' => 2048
        ];

        $this->upload->initialize($config);

        // Upload multiple images
        $upload_errors = [];
        $uploaded_files = [];
        $file_count = count($_FILES['project_images']['name']);

        for ($i = 0; $i < $file_count; $i++) {
            $_FILES['project_image'] = [
                'name' => $_FILES['project_images']['name'][$i],
                'type' => $_FILES['project_images']['type'][$i],
                'tmp_name' => $_FILES['project_images']['tmp_name'][$i],
                'error' => $_FILES['project_images']['error'][$i],
                'size' => $_FILES['project_images']['size'][$i]
            ];

            // Set unique filename
            $config['file_name'] = uniqid() . '_' . $_FILES['project_image']['name'];
            $this->upload->initialize($config);

            if ($this->upload->do_upload('project_image')) {
                $file_data = $this->upload->data();

                // Prepare image data
                $image_data = [
                    'project_id' => $project_id,
                    'image_name' => $file_data['file_name'],
                    'is_primary' => ($i === 0) ? 1 : 0, // First image is primary
                    'created_at' => date('Y-m-d H:i:s'),
                    'updated_at' => date('Y-m-d H:i:s')
                ];

                // Insert image data
                $this->Portfolio_model->insert_project_image($image_data);
                $uploaded_files[] = $file_data['file_name'];
            } else {
                $upload_errors[] = $this->upload->display_errors('', '');
            }
        }

        // Check if any images were uploaded
        if (empty($uploaded_files)) {
            // Delete the project since no images were uploaded
            $this->Portfolio_model->delete_project($project_id);
            echo json_encode(['status' => 'error', 'message' => 'Failed to upload any images: ' . implode(', ', $upload_errors)]);
            return;
        }

        // Return success response
        echo json_encode([
            'status' => 'success',
            'message' => 'Project added successfully with ' . count($uploaded_files) . ' images',
            'errors' => $upload_errors // Include any errors that occurred during upload
        ]);
    }

    public function edit_portfolio_project($id)
    {
        $data['title'] = 'Edit Portfolio Project';
        $data['project'] = $this->Portfolio_model->get_project_by_id($id);

        if (empty($data['project'])) {
            redirect('admin/portfolio_projects');
        }

        $this->load->view('admin/edit_portfolio_project', $data);
    }

    public function update_portfolio_project()
    {
        $project_id = $this->input->post('project_id');
        $project = $this->Portfolio_model->get_project_by_id($project_id);

        if (empty($project)) {
            echo json_encode(['status' => 'error', 'message' => 'Project not found']);
            return;
        }

        $data = [
            'title' => $this->input->post('title'),
            'description' => $this->input->post('description'),
            'category' => $this->input->post('category'),
            'project_url' => $this->input->post('project_url'),
            'updated_at' => date('Y-m-d H:i:s')
        ];

        // Update project data
        $this->Portfolio_model->update_project($project_id, $data);

        // Check if new images were uploaded
        if (isset($_FILES['project_images']) && !empty($_FILES['project_images']['name'][0])) {
            // Configure upload
            $config = [
                'upload_path' => './uploads/',
                'allowed_types' => 'jpg|jpeg|png|gif',
                'max_size' => 2048
            ];

            $this->upload->initialize($config);

            // Upload multiple images
            $upload_errors = [];
            $uploaded_files = [];
            $file_count = count($_FILES['project_images']['name']);

            for ($i = 0; $i < $file_count; $i++) {
                $_FILES['project_image'] = [
                    'name' => $_FILES['project_images']['name'][$i],
                    'type' => $_FILES['project_images']['type'][$i],
                    'tmp_name' => $_FILES['project_images']['tmp_name'][$i],
                    'error' => $_FILES['project_images']['error'][$i],
                    'size' => $_FILES['project_images']['size'][$i]
                ];

                // Set unique filename
                $config['file_name'] = uniqid() . '_' . $_FILES['project_image']['name'];
                $this->upload->initialize($config);

                if ($this->upload->do_upload('project_image')) {
                    $file_data = $this->upload->data();

                    // Prepare image data
                    $image_data = [
                        'project_id' => $project_id,
                        'image_name' => $file_data['file_name'],
                        'is_primary' => 0, // Not primary by default
                        'created_at' => date('Y-m-d H:i:s'),
                        'updated_at' => date('Y-m-d H:i:s')
                    ];

                    // Insert image data
                    $this->Portfolio_model->insert_project_image($image_data);
                    $uploaded_files[] = $file_data['file_name'];
                } else {
                    $upload_errors[] = $this->upload->display_errors('', '');
                }
            }
        }

        echo json_encode(['status' => 'success', 'message' => 'Project updated successfully']);
    }

    public function set_primary_image()
    {
        $image_id = $this->input->post('image_id');
        $project_id = $this->input->post('project_id');

        if (!$image_id || !$project_id) {
            echo json_encode(['status' => 'error', 'message' => 'Invalid request']);
            return;
        }

        $this->Portfolio_model->set_primary_image($image_id, $project_id);
        echo json_encode(['status' => 'success', 'message' => 'Primary image updated']);
    }

    public function delete_project_image($image_id)
    {
        if (!$image_id) {
            echo json_encode(['status' => 'error', 'message' => 'Invalid image ID']);
            return;
        }

        // Get image details
        $this->db->where('id', $image_id);
        $image = $this->db->get('portfolio_project_images')->row_array();

        if (!$image) {
            echo json_encode(['status' => 'error', 'message' => 'Image not found']);
            return;
        }

        // Delete the image file
        if (file_exists('./uploads/' . $image['image_name'])) {
            unlink('./uploads/' . $image['image_name']);
        }

        // Delete from database
        $this->Portfolio_model->delete_project_image($image_id);

        // If this was the primary image, set another image as primary
        if ($image['is_primary'] == 1) {
            $this->db->where('project_id', $image['project_id']);
            $this->db->limit(1);
            $new_primary = $this->db->get('portfolio_project_images')->row_array();

            if ($new_primary) {
                $this->Portfolio_model->set_primary_image($new_primary['id'], $image['project_id']);
            }
        }

        echo json_encode(['status' => 'success', 'message' => 'Image deleted successfully']);
    }

    public function delete_portfolio_project($id)
    {
        $project = $this->Portfolio_model->get_project_by_id($id);

        if (empty($project)) {
            echo json_encode(['status' => 'error', 'message' => 'Project not found']);
            return;
        }

        // Delete all project images
        if (!empty($project['images'])) {
            foreach ($project['images'] as $image) {
                if (file_exists('./uploads/' . $image['image_name'])) {
                    unlink('./uploads/' . $image['image_name']);
                }
            }
        }

        $result = $this->Portfolio_model->delete_project($id);

        if ($result) {
            echo json_encode(['status' => 'success', 'message' => 'Project deleted successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to delete project']);
        }
    }

    // ------------------ general settings ----------------//
    public function general_setting_admin()
    {
        $data['title'] = 'Admin | General Settings';
        $data['smtp_settings'] = $this->Settings_model->get_smtp_settings();
        $data['razorpay_settings'] = $this->Settings_model->get_razorpay_settings();
        $data['cashfree_settings'] = $this->Settings_model->get_cashfree_settings();
        $data['google_oauth_settings'] = $this->Settings_model->get_google_oauth_settings();
        $data['maintenance_settings'] = $this->Settings_model->get_maintenance_settings();
        $data['payment_reminder_settings'] = $this->Settings_model->get_payment_reminder_settings();
        $data['turnstile_settings'] = $this->Settings_model->get_turnstile_settings();
        $data['social_media_settings'] = $this->Settings_model->get_social_media_settings();
        $this->load->view('admin/general_setting_admin', $data);
    }

    /**
     * Update SMTP Settings
     */
    public function update_smtp_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'protocol' => $this->input->post('protocol'),
            'smtp_host' => $this->input->post('smtp_host'),
            'smtp_port' => $this->input->post('smtp_port'),
            'smtp_user' => $this->input->post('smtp_user'),
            'smtp_pass' => $this->input->post('smtp_pass'),
            'mailtype' => $this->input->post('mailtype'),
            'smtp_crypto' => $this->input->post('smtp_crypto'),
            'charset' => $this->input->post('charset'),
            'newline' => "\r\n",
            'wordwrap' => true
        ];

        if ($this->Settings_model->update_smtp_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'SMTP settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update SMTP settings.'
            ]);
        }
    }

    /**
     * Update Razorpay Settings
     */
    public function update_razorpay_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'live_key_id' => $this->input->post('live_key_id'),
            'live_key_secret' => $this->input->post('live_key_secret'),
            'test_key_id' => $this->input->post('test_key_id'),
            'test_key_secret' => $this->input->post('test_key_secret'),
            'is_active' => $this->input->post('is_active') ? true : false
        ];

        if ($this->Settings_model->update_razorpay_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Razorpay settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update Razorpay settings.'
            ]);
        }
    }

    /**
     * Update Cashfree Settings
     */
    public function update_cashfree_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'live_app_id' => $this->input->post('live_app_id'),
            'live_secret_key' => $this->input->post('live_secret_key'),
            'test_app_id' => $this->input->post('test_app_id'),
            'test_secret_key' => $this->input->post('test_secret_key'),
            'webhook_secret' => $this->input->post('webhook_secret'),
            'is_active' => $this->input->post('is_active') ? true : false
        ];

        if ($this->Settings_model->update_cashfree_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Cashfree settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update Cashfree settings.'
            ]);
        }
    }

    /**
     * Update Google OAuth Settings
     */
    public function update_google_oauth_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'client_id' => $this->input->post('client_id'),
            'client_secret' => $this->input->post('client_secret'),
            'is_active' => $this->input->post('is_active') ? true : false
        ];

        if ($this->Settings_model->update_google_oauth_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Google OAuth settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update Google OAuth settings.'
            ]);
        }
    }

    /**
     * Send a test email to verify SMTP settings
     */
    public function send_test_email()
    {
        $this->output->set_content_type('application/json');

        $to_email = $this->input->post('email');

        if (empty($to_email)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Email address is required.'
            ]);
            return;
        }

        // Send a simple test email using the mail helper with user-friendly feedback
        $result = send_mail_with_user_feedback(
            $to_email,
            'SMTP Test Email',
            'This is a test email to verify your SMTP settings are working correctly.',
            'Arknox System'
        );

        // Return the result
        if ($result['success']) {
            echo json_encode([
                'status' => 'success',
                'message' => "Test email sent successfully to {$to_email}"
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to send the mail. Please check your SMTP settings and try again.'
            ]);
        }
    }

    /**
     * Update Maintenance Mode Settings
     */
    public function update_maintenance_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'is_active' => $this->input->post('is_active') ? true : false,
            'title' => $this->input->post('title') ?: 'Site Under Maintenance',
            'message' => $this->input->post('message') ?: 'Our website is currently undergoing maintenance. Please check back later.'
        ];

        if ($this->Settings_model->update_maintenance_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Maintenance settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update maintenance settings.'
            ]);
        }
    }

    /**
     * Update Payment Reminder Settings
     */
    public function update_payment_reminder_settings()
    {
        $this->output->set_content_type('application/json');

        $frequency_days = (int)$this->input->post('frequency_days');
        if ($frequency_days < 1) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Frequency must be at least 1 day.'
            ]);
            return;
        }

        $data = [
            'frequency_days' => $frequency_days,
            'is_active' => $this->input->post('is_active') ? true : false,
            'last_sent' => $this->input->post('reset_last_sent') ? null : $this->Settings_model->get_payment_reminder_settings()['last_sent']
        ];

        if ($this->Settings_model->update_payment_reminder_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Payment reminder settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update payment reminder settings.'
            ]);
        }
    }

    public function add_social_media_link()
    {
        $platform = $this->input->post('platform');
        $url = $this->input->post('url');
        $icon = $this->input->post('icon');
        $is_active = $this->input->post('is_active') ? true : false;

        // Validate required fields
        if (empty($platform) || empty($url)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Platform name and URL are required.'
            ]);
            return;
        }

        // Validate URL format
        if (!filter_var($url, FILTER_VALIDATE_URL) && !preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Please enter a valid URL or phone number.'
            ]);
            return;
        }

        $link_data = [
            'platform' => $platform,
            'url' => $url,
            'icon' => $icon ?: 'fas fa-link',
            'is_active' => $is_active
        ];

        if ($this->Settings_model->add_social_media_link($link_data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Social media link added successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to add social media link.'
            ]);
        }
    }

    public function update_social_media_link()
    {
        $link_id = $this->input->post('link_id');
        $platform = $this->input->post('platform');
        $url = $this->input->post('url');
        $icon = $this->input->post('icon');
        $is_active = $this->input->post('is_active') ? true : false;

        // Validate required fields
        if (empty($link_id) || empty($platform) || empty($url)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Link ID, platform name and URL are required.'
            ]);
            return;
        }

        // Validate URL format
        if (!filter_var($url, FILTER_VALIDATE_URL) && !preg_match('/^\+?[1-9]\d{1,14}$/', $url)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Please enter a valid URL or phone number.'
            ]);
            return;
        }

        $link_data = [
            'platform' => $platform,
            'url' => $url,
            'icon' => $icon ?: 'fas fa-link',
            'is_active' => $is_active
        ];

        if ($this->Settings_model->update_social_media_link($link_id, $link_data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Social media link updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update social media link.'
            ]);
        }
    }

    public function delete_social_media_link()
    {
        $link_id = $this->input->post('link_id');

        if (empty($link_id)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Link ID is required.'
            ]);
            return;
        }

        if ($this->Settings_model->delete_social_media_link($link_id)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Social media link deleted successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to delete social media link.'
            ]);
        }
    }

    public function get_social_media_links()
    {
        $settings = $this->Settings_model->get_social_media_settings();
        echo json_encode($settings['links'] ?? []);
    }



    // ------------------ add admin settings ----------------//
    public function add_admin_view()
    {
        $data['title'] = 'Arknox | Add Admin';
        $this->load->view('admin/add_admin_view', $data);
    }

    //------------------- get the admin settings ----------------//
    public function get_admins()
    {
        $admins = $this->Admin_model->get_all_admins();
        echo json_encode($admins);
    }

    public function add_admin()
    {
        $data = [
            'email' => $this->input->post('email'),
            'username' => $this->input->post('username'),
            'password' => password_hash($this->input->post('password'), PASSWORD_BCRYPT)
        ];

        // Check if 2FA should be enabled
        $enable_2fa = $this->input->post('enable_2fa');
        if ($enable_2fa) {
            // Generate a secret key for 2FA
            $secret = $this->google2fa_lib->generateSecretKey();
            $data['google_2fa_secret'] = $secret;
            $data['is_2fa_enabled'] = 1;
        }

        $result = $this->Admin_model->add_admin($data);

        if ($result && $enable_2fa) {
            // Get the newly created admin ID
            $admin_id = $this->db->insert_id();

            // Return success with 2FA setup info
            echo json_encode([
                'status' => 'success_with_2fa',
                'admin_id' => $admin_id,
                'message' => 'Admin created successfully. 2FA has been enabled and needs to be set up.'
            ]);
        } else {
            echo json_encode(['status' => $result ? 'success' : 'error']);
        }
    }

    public function update_admin($id)
    {
        $data = [
            'email' => $this->input->post('email'),
            'username' => $this->input->post('username')
        ];

        if ($this->input->post('password')) {
            $data['password'] = password_hash($this->input->post('password'), PASSWORD_BCRYPT);
        }

        $result = $this->Admin_model->update_admin($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    public function delete_admin($id)
    {
        $result = $this->Admin_model->delete_admin($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Cleanup expired remember me tokens
     * This method can be called manually or via cron job
     */
    public function cleanup_remember_tokens()
    {
        $this->load->model('TwoFactor_model');

        $result = $this->TwoFactor_model->cleanup_expired_tokens();

        if ($this->input->is_ajax_request()) {
            echo json_encode([
                'status' => $result ? 'success' : 'error',
                'message' => $result ? 'Expired remember tokens cleaned up successfully.' : 'Failed to cleanup expired tokens.'
            ]);
        } else {
            echo $result ? 'Cleanup completed successfully.' : 'Cleanup failed.';
        }
    }

    /**
     * Generate 2FA setup for a specific admin
     */
    public function generate_admin_2fa_setup($admin_id)
    {
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        try {
            // Get admin details
            $this->db->where('id', $admin_id);
            $admin = $this->db->get('admins')->row_array();

            if (!$admin) {
                echo json_encode(['status' => 'error', 'message' => 'Admin not found.']);
                return;
            }

            // Check if 2FA is already enabled
            if ($admin['is_2fa_enabled']) {
                echo json_encode(['status' => 'error', 'message' => '2FA is already enabled for this admin.']);
                return;
            }

            // Load the library
            $this->load->library('google2fa_lib');

            // Generate new secret
            $secret = $this->google2fa_lib->generateSecretKey();

            // Store temporary secret
            $this->TwoFactor_model->store_temp_secret($admin_id, $secret);

            // Generate QR code URL
            $qr_code_url = $this->google2fa_lib->getQRCodeUrl(
                'ArKnox Admin',
                $admin['email'],
                $secret
            );

            echo json_encode([
                'status' => 'success',
                'qr_code_url' => $qr_code_url,
                'secret' => $secret,
                'admin_email' => $admin['email'],
                'debug' => [
                    'secret_length' => strlen($secret),
                    'qr_url_length' => strlen($qr_code_url)
                ]
            ]);
        } catch (Exception $e) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Error generating QR code: ' . $e->getMessage()
            ]);
        }
    }

    /**
     * Enable 2FA for a specific admin
     */
    public function enable_admin_2fa($admin_id)
    {
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        $code = $this->input->post('code');

        if (empty($code)) {
            echo json_encode(['status' => 'error', 'message' => 'Please enter the verification code.']);
            return;
        }

        // Validate code format
        if (!preg_match('/^\d{6}$/', $code)) {
            echo json_encode(['status' => 'error', 'message' => 'Code must be 6 digits.']);
            return;
        }

        // Get temporary secret
        $secret = $this->TwoFactor_model->get_2fa_secret($admin_id);
        if (!$secret) {
            echo json_encode(['status' => 'error', 'message' => 'No setup in progress. Please generate QR code first.']);
            return;
        }

        // Verify the code
        if ($this->google2fa_lib->verifyKey($secret, $code)) {
            // Enable 2FA
            if ($this->TwoFactor_model->enable_2fa($admin_id, $secret)) {
                echo json_encode(['status' => 'success', 'message' => '2FA has been enabled successfully for this admin.']);
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Failed to enable 2FA. Please try again.']);
            }
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Invalid verification code. Please try again.']);
        }
    }

    /**
     * Disable 2FA for a specific admin
     */
    public function disable_admin_2fa($admin_id)
    {
        if (!$this->input->is_ajax_request()) {
            show_404();
            return;
        }

        // Disable 2FA
        if ($this->TwoFactor_model->disable_2fa($admin_id)) {
            echo json_encode(['status' => 'success', 'message' => '2FA has been disabled successfully for this admin.']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to disable 2FA. Please try again.']);
        }
    }

    //-------------------- employeee ------------------------------//

    public function add_employee_view()
    {
        $data['title'] = 'Arknox | Add Employee';
        $this->load->view('admin/add_employee', $data);
    }

    // Main employee management page (handles both GET and POST)
    public function add_employee()
    {
        // If this is a POST request, handle employee data submission
        if ($this->input->method() === 'post') {
            $this->load->model('Admin_model');

            $email = $this->input->post('email');
            $phone = $this->input->post('phone');

            $existing_employee = $this->Admin_model->check_existing_employee($email, $phone);

            if ($existing_employee) {
                echo json_encode(['status' => 'error', 'message' => 'Email or phone number already exists.']);
                return;
            }

            $data = array(
                'email' => $email,
                'name' => $this->input->post('name'),
                'position' => $this->input->post('position'),
                'salary' => $this->input->post('salary'),
                'phone' => $phone,
                'blood_group' => $this->input->post('blood_group'),
                'religion' => $this->input->post('religion'),
                'gender' => $this->input->post('gender'),
                'age' => $this->input->post('age'),
                'address' => $this->input->post('address'),
                'date_of_birth' => $this->input->post('date_of_birth'),
                'starting_date' => $this->input->post('starting_date'),
                'ending_date' => $this->input->post('ending_date'),
                'emp_number' => $this->input->post('emp_number'),
                'status' => 'active'
            );

            $result = $this->Admin_model->insert_employee($data);

            if ($result) {
                echo json_encode(['status' => 'success', 'message' => 'Employee added successfully.']);
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Failed to add employee.']);
            }
        } else {
            // GET request - show the employee management page
            $data['title'] = 'Arknox | Employee Management';
            $this->load->view('admin/add_employee', $data);
        }
    }


    public function get_all_employees()
    {
        $this->load->model('Admin_model');
        echo json_encode($this->Admin_model->get_all_employees());
    }

    public function update_employee($id)
    {
        $this->load->model('Admin_model');
        $data = array(
            'email' => $this->input->post('email'),
            'name' => $this->input->post('name'),
            'position' => $this->input->post('position'),
            'salary' => $this->input->post('salary'),
            'phone' => $this->input->post('phone'),
            'address' => $this->input->post('address'),
            'blood_group' => $this->input->post('blood_group'),
            'religion' => $this->input->post('religion'),
            'gender' => $this->input->post('gender'),
            'age' => $this->input->post('age'),
            'date_of_birth' => $this->input->post('date_of_birth'),
            'starting_date' => $this->input->post('starting_date'),
            'ending_date' => $this->input->post('ending_date')
        );

        $result = $this->Admin_model->update_employee($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    public function delete_employee($id)
    {
        $this->load->model('Admin_model');
        $result = $this->Admin_model->delete_employee($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    public function generate_emp_id()
    {
        $this->load->model('Admin_model');

        $position = $this->input->post('position');
        $start_date = $this->input->post('start_date');

        if (!$position || !$start_date) {
            echo json_encode(['status' => 'error', 'message' => 'Position and Start Date are required to generate Employee ID.']);
            return;
        }
        $emp_id = $this->Admin_model->generate_emp_number($position, $start_date);

        echo json_encode(['status' => 'success', 'emp_id' => $emp_id]);
    }

    /* ---------------------- get all the pending payments ----------------- */

    /**
     * Display Pending Payments Page
     */
    public function pending_payments()
    {
        $data['title'] = 'Pending Payments';
        $this->load->view('admin/pending_payments', $data);
    }

    /**
     * Get All Pending Payments
     */
    public function get_pending_payments()
    {
        $this->output->set_content_type('application/json');
        $payments = $this->Admin_model->get_pending_payments();
        echo json_encode($payments);
    }

    /**
     * Approve a Payment
     */
    public function approve_payment($offline_payment_id)
    {
        $this->output->set_content_type('application/json');

        if (!$offline_payment_id) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Invalid payment ID.'
            ]);
            return;
        }

        $offline_data = [
            'status' => 'success'
        ];

        $period_data = [
            'payment_status' => 'success',
            'last_payment_date' => date('Y-m-d')
        ];

        if ($this->Admin_model->update_payment($offline_payment_id, $offline_data, $period_data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Payment approved successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to approve payment. Ensure the corresponding payment period exists.'
            ]);
        }
    }

    /* ---------------- get reject payments ------------------ */
    /**
     * Display Pending Payments Page
     */
    public function rejected_payment()
    {
        $data['title'] = 'Rejected Payments';
        $this->load->view('admin/rejected_payments', $data);
    }

    /**
     * Get All Rejected Payments
     */
    public function get_rejected_payments()
    {
        $this->output->set_content_type('application/json');
        $payments = $this->Admin_model->get_rejected_payments();
        echo json_encode($payments);
    }

    /* ---------------- get success payments ------------------ */
    /**
     * Display Pending Payments Page
     */
    public function success_payment()
    {
        $data['title'] = 'Success Payments';
        $this->load->view('admin/success_payments', $data);
    }
    /**
     * Get All Success Payments
     */
    public function get_success_payments()
    {
        $this->output->set_content_type('application/json');
        $payments = $this->Admin_model->get_success_payments();
        echo json_encode($payments);
    }

    /* ---------------- offline payment settings ------------------ */
    public function offline_payment_settings()
    {
        $data['title'] = 'Offline Payment Settings';
        $data['settings'] = $this->Admin_model->get_offline_payment_settings();
        $this->load->view('admin/offline_payment_settings', $data);
    }
    /**
     * Update Offline Payment Settings
     */
    public function update_offline_payment_settings()
    {
        $this->output->set_content_type('application/json');

        $instructions = $this->input->post('instructions');
        $is_active = $this->input->post('is_active') ? 1 : 0;

        $data = [
            'instructions' => $instructions,
            'is_active' => $is_active
        ];

        if ($this->Admin_model->update_offline_payment_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update settings.'
            ]);
        }
    }

    /**
     * Update Turnstile Settings
     */
    public function update_turnstile_settings()
    {
        $this->output->set_content_type('application/json');

        $data = [
            'testing_mode' => $this->input->post('testing_mode') ? true : false,
            'production_site_key' => $this->input->post('production_site_key') ?: '',
            'production_secret_key' => $this->input->post('production_secret_key') ?: '',
            'test_site_key' => $this->input->post('test_site_key') ?: '1x00000000000000000000AA',
            'test_secret_key' => $this->input->post('test_secret_key') ?: '1x0000000000000000000000000000000AA',
            'theme' => $this->input->post('theme') ?: 'light',
            'size' => $this->input->post('size') ?: 'normal',
            'retry' => $this->input->post('retry') ?: 'auto',
            'retry_interval' => (int)($this->input->post('retry_interval') ?: 8000),
            'refresh_expired' => $this->input->post('refresh_expired') ?: 'auto',
            'timeout' => (int)($this->input->post('timeout') ?: 30),
            'required' => $this->input->post('required') ? true : false,
            'verify_url' => $this->input->post('verify_url') ?: 'https://challenges.cloudflare.com/turnstile/v0/siteverify'
        ];

        if ($this->Settings_model->update_turnstile_settings($data)) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Turnstile settings updated successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to update Turnstile settings.'
            ]);
        }
    }

    /**
     * Upload Images for Summernote Editor (Base64)
     */
    public function upload_editor_image()
    {
        $this->output->set_content_type('application/json');

        // Check if file was uploaded
        if (isset($_FILES['file']) && !empty($_FILES['file']['name'])) {
            $file = $_FILES['file'];

            // Verify file type
            $allowed_types = ['image/jpeg', 'image/png', 'image/gif', 'image/jpg'];
            if (!in_array($file['type'], $allowed_types)) {
                echo json_encode([
                    'status' => 'error',
                    'message' => 'Only JPEG, PNG and GIF images are allowed.'
                ]);
                return;
            }

            // Check file size (max 2MB)
            if ($file['size'] > 2097152) { // 2MB in bytes
                echo json_encode([
                    'status' => 'error',
                    'message' => 'File size exceeds 2MB limit.'
                ]);
                return;
            }

            // Read file content and convert to base64
            $image_data = file_get_contents($file['tmp_name']);
            $base64_image = 'data:' . $file['type'] . ';base64,' . base64_encode($image_data);

            echo json_encode([
                'status' => 'success',
                'url' => $base64_image
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'No file uploaded.'
            ]);
        }
    }

    /**
     * Display All Pending Payments Page
     */
    public function payment_pending()
    {
        $data['title'] = 'All Pending Payments';
        $this->load->view('admin/payment_pending', $data);
    }

    /**
     * Get All Pending Payments from payment_periods table
     */
    public function get_all_pending_payments()
    {
        $this->output->set_content_type('application/json');
        $payments = $this->Admin_model->get_all_pending_payments();
        echo json_encode($payments);
    }

    /**
     * Send payment reminder email to a specific user
     */
    public function send_payment_reminder()
    {
        $this->output->set_content_type('application/json');

        $user_id = $this->input->post('user_id');

        if (!$user_id) {
            echo json_encode([
                'status' => 'error',
                'message' => 'User ID is required.'
            ]);
            return;
        }

        $result = $this->Admin_model->send_payment_reminder_email($user_id);

        if ($result) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Payment reminder email sent successfully.'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to send payment reminder email. Please check user details and pending payments.'
            ]);
        }
    }

    /**
     * Display All Completed Payments Page
     */
    public function payment_completed()
    {
        $data['title'] = 'All Completed Payments';
        $this->load->view('admin/payment_completed', $data);
    }

    /**
     * Get All Completed Payments from payment_periods table
     */
    public function get_all_completed_payments()
    {
        $this->output->set_content_type('application/json');
        $payments = $this->Admin_model->get_all_completed_payments();
        echo json_encode($payments);
    }

    // ==================== BLOG MANAGEMENT ====================

    /**
     * Display all blog posts
     */
    public function blog_posts()
    {
        $data['title'] = 'Blog Posts Management';
        $data['posts'] = $this->Blog_model->get_all_posts();
        $this->load->view('admin/blog_posts', $data);
    }

    /**
     * Show add new blog post form
     */
    public function add_blog_post()
    {
        $data['title'] = 'Add New Blog Post';
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['tags'] = $this->Blog_model->get_all_tags();
        $this->load->view('admin/add_blog_post', $data);
    }

    /**
     * Save new blog post
     */
    public function save_blog_post()
    {
        $this->load->library('upload');

        $post_data = [
            'title' => $this->input->post('title'),
            'slug' => $this->input->post('slug') ?: $this->Blog_model->generate_slug($this->input->post('title')),
            'content' => $this->input->post('content'),
            'excerpt' => $this->input->post('excerpt'),
            'category_id' => $this->input->post('category_id') ?: null,
            'author_id' => $this->session->userdata('user_id') ?: $this->session->userdata('id'),
            'status' => $this->input->post('status'),
            'meta_title' => $this->input->post('meta_title'),
            'meta_description' => $this->input->post('meta_description'),
            'created_at'       => date('Y-m-d H:i:s'),
        ];

        // Handle featured image upload
        if (!empty($_FILES['featured_image']['name'])) {
            $upload_path = './uploads/blog/';
            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'gif|jpg|png|jpeg|webp';
            $config['max_size'] = 5120; // 5MB
            $config['file_name'] = time() . '_' . $_FILES['featured_image']['name'];

            $this->upload->initialize($config);

            if ($this->upload->do_upload('featured_image')) {
                $upload_data = $this->upload->data();
                $post_data['featured_image'] = $upload_data['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => $this->upload->display_errors()]);
                return;
            }
        }

        $post_id = $this->Blog_model->create_post($post_data);

        if ($post_id) {
            // Handle tags
            $tag_ids = $this->input->post('tag_ids');
            if ($tag_ids) {
                $this->Blog_model->add_post_tags($post_id, $tag_ids);
            }

            // Update sitemap if post is published
            if ($post_data['status'] === 'published') {
                $this->load->library('sitemap_manager');
                $post_data['id'] = $post_id; // Add the post ID for sitemap management
                $this->sitemap_manager->add_blog_post($post_data);
            }

            echo json_encode(['status' => 'success', 'message' => 'Blog post created successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to create blog post']);
        }
    }

    /**
     * Show edit blog post form
     */
    public function edit_blog_post($id)
    {
        $data['post'] = $this->Blog_model->get_post_by_id($id);

        if (!$data['post']) {
            show_404();
            return;
        }

        $data['title'] = 'Edit Blog Post';
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['tags'] = $this->Blog_model->get_all_tags();
        $data['post_tags'] = array_column($data['post']['tags'], 'id');

        $this->load->view('admin/edit_blog_post', $data);
    }

    /**
     * Update blog post
     */
    public function update_blog_post($id)
    {
        $this->load->library('upload');

        $post_data = [
            'title' => $this->input->post('title'),
            'slug' => $this->input->post('slug'),
            'content' => $this->input->post('content'),
            'excerpt' => $this->input->post('excerpt'),
            'category_id' => $this->input->post('category_id') ?: null,
            'status' => $this->input->post('status'),
            'meta_title' => $this->input->post('meta_title'),
            'meta_description' => $this->input->post('meta_description'),
            'updated_at'       => date('Y-m-d H:i:s'),
        ];

        // Handle featured image upload
        if (!empty($_FILES['featured_image']['name'])) {
            $upload_path = './uploads/blog/';
            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'gif|jpg|png|jpeg|webp';
            $config['max_size'] = 5120; // 5MB
            $config['file_name'] = time() . '_' . $_FILES['featured_image']['name'];

            $this->upload->initialize($config);

            if ($this->upload->do_upload('featured_image')) {
                // Delete old image
                $old_post = $this->Blog_model->get_post_by_id($id);
                if ($old_post['featured_image'] && file_exists($upload_path . $old_post['featured_image'])) {
                    unlink($upload_path . $old_post['featured_image']);
                }

                $upload_data = $this->upload->data();
                $post_data['featured_image'] = $upload_data['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => $this->upload->display_errors()]);
                return;
            }
        }

        try {
            // Get old post data for sitemap comparison
            $old_post = $this->Blog_model->get_post_by_id($id);

            $result = $this->Blog_model->update_post($id, $post_data);

            if ($result) {
                // Handle tags
                $tag_ids = $this->input->post('tag_ids');
                $this->Blog_model->add_post_tags($id, $tag_ids ?: []);

                // Update sitemap based on status changes
                $this->load->library('sitemap_manager');
                $new_post_data = $post_data;
                $new_post_data['id'] = $id;
                $this->sitemap_manager->update_blog_post($old_post, $new_post_data);

                echo json_encode(['status' => 'success', 'message' => 'Blog post updated successfully']);
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Failed to update blog post. Please check the data and try again.']);
            }
        } catch (Exception $e) {
            log_message('error', 'Admin update_blog_post exception: ' . $e->getMessage());
            echo json_encode(['status' => 'error', 'message' => 'An unexpected error occurred while updating the blog post.']);
        }
    }

    /**
     * Delete blog post
     */
    public function delete_blog_post($id)
    {
        // Get post data to delete featured image and remove from sitemap
        $post = $this->Blog_model->get_post_by_id($id);

        if ($post && $post['featured_image']) {
            $image_path = './uploads/blog/' . $post['featured_image'];
            if (file_exists($image_path)) {
                unlink($image_path);
            }
        }

        $result = $this->Blog_model->delete_post($id);

        if ($result && $post) {
            // Remove from sitemap if it was published
            if ($post['status'] === 'published') {
                $this->load->library('sitemap_manager');
                $this->sitemap_manager->remove_blog_post($post);
            }
        }

        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Toggle blog post status (published/draft)
     */
    public function toggle_blog_post_status($id)
    {
        // Get current post data
        $post = $this->Blog_model->get_post_by_id($id);

        if (!$post) {
            echo json_encode(['status' => 'error', 'message' => 'Post not found']);
            return;
        }

        // Toggle status
        $new_status = ($post['status'] === 'published') ? 'draft' : 'published';

        $update_data = [
            'status' => $new_status,
            'updated_at' => date('Y-m-d H:i:s')
        ];

        // Set published_at if changing to published
        if ($new_status === 'published' && empty($post['published_at'])) {
            $update_data['published_at'] = date('Y-m-d H:i:s');
        }

        $result = $this->Blog_model->update_post($id, $update_data);

        if ($result) {
            // Update sitemap based on status change
            $this->load->library('sitemap_manager');
            $new_post_data = $post;
            $new_post_data['status'] = $new_status;
            $this->sitemap_manager->update_blog_post($post, $new_post_data);

            echo json_encode([
                'status' => 'success',
                'message' => 'Post status updated successfully',
                'new_status' => $new_status
            ]);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to update post status']);
        }
    }

    // ==================== BLOG CATEGORIES ====================

    /**
     * Display blog categories management
     */
    public function blog_categories()
    {
        $data['title'] = 'Blog Categories Management';
        $data['categories'] = $this->Blog_model->get_all_categories();
        $this->load->view('admin/blog_categories', $data);
    }

    /**
     * Save new category
     */
    public function save_blog_category()
    {
        $data = [
            'name' => $this->input->post('name'),
            'slug' => $this->input->post('slug') ?: $this->Blog_model->generate_slug($this->input->post('name')),
            'description' => $this->input->post('description')
        ];

        $result = $this->Blog_model->create_category($data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Update category
     */
    public function update_blog_category($id)
    {
        $data = [
            'name' => $this->input->post('name'),
            'slug' => $this->input->post('slug'),
            'description' => $this->input->post('description')
        ];

        $result = $this->Blog_model->update_category($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Delete category
     */
    public function delete_blog_category($id)
    {
        $result = $this->Blog_model->delete_category($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    // ==================== BLOG TAGS ====================

    /**
     * Display blog tags management
     */
    public function blog_tags()
    {
        $data['title'] = 'Blog Tags Management';
        $data['tags'] = $this->Blog_model->get_all_tags();
        $this->load->view('admin/blog_tags', $data);
    }

    /**
     * Save new tag
     */
    public function save_blog_tag()
    {
        $data = [
            'name' => $this->input->post('name'),
            'slug' => $this->input->post('slug') ?: $this->Blog_model->generate_slug($this->input->post('name'))
        ];

        $result = $this->Blog_model->create_tag($data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Update tag
     */
    public function update_blog_tag($id)
    {
        $data = [
            'name' => $this->input->post('name'),
            'slug' => $this->input->post('slug')
        ];

        $result = $this->Blog_model->update_tag($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Delete tag
     */
    public function delete_blog_tag($id)
    {
        $result = $this->Blog_model->delete_tag($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    // ==================== ECOMMERCE STORE MANAGEMENT ====================

    /**
     * Display store products management
     */
    public function store_products()
    {
        $data['title'] = 'Store Products Management';
        $data['products'] = $this->Store_model->get_all_products();
        $data['categories'] = $this->Store_model->get_all_categories();
        $this->load->view('admin/store_products', $data);
    }

    /**
     * Display add product form
     */
    public function add_store_product()
    {
        $data['title'] = 'Add New Product';
        $data['categories'] = $this->Store_model->get_all_categories();
        $this->load->view('admin/add_store_product', $data);
    }

    /**
     * Save new product
     */
    public function save_store_product()
    {
        $this->output->set_content_type('application/json');

        $product_data = [
            'title' => $this->input->post('title'),
            'slug' => $this->input->post('slug') ?: $this->Store_model->generate_slug($this->input->post('title')),
            'description' => $this->input->post('description'),
            'short_description' => $this->input->post('short_description'),
            'category_id' => $this->input->post('category_id'),
            'price' => $this->input->post('price'),
            'discount_price' => $this->input->post('discount_price') ?: null,
            'demo_url' => $this->input->post('demo_url'),
            'technologies' => $this->input->post('technologies'),
            'features' => $this->input->post('features'),
            'requirements' => $this->input->post('requirements'),
            'file_size' => $this->input->post('file_size'),
            'version' => $this->input->post('version') ?: '1.0',
            'status' => $this->input->post('status'),
            'featured' => $this->input->post('featured') ? 1 : 0
        ];

        // Handle featured image upload
        if (isset($_FILES['featured_image']) && !empty($_FILES['featured_image']['name'])) {
            $upload_path = './uploads/store/products/';

            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'jpg|jpeg|png|gif';
            $config['max_size'] = 5120; // 5MB
            $config['file_name'] = time() . '_' . $_FILES['featured_image']['name'];

            $this->upload->initialize($config);

            if ($this->upload->do_upload('featured_image')) {
                $upload_data = $this->upload->data();
                $product_data['featured_image'] = $upload_data['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => $this->upload->display_errors()]);
                return;
            }
        }

        // Handle gallery images upload
        if (isset($_FILES['gallery_images']) && !empty($_FILES['gallery_images']['name'][0])) {
            $gallery_images = [];
            $upload_path = './uploads/store/products/';

            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'jpg|jpeg|png|gif|webp';
            $config['max_size'] = 5120; // 5MB

            $files = $_FILES['gallery_images'];
            for ($i = 0; $i < count($files['name']); $i++) {
                if (!empty($files['name'][$i])) {
                    $_FILES['gallery_image'] = [
                        'name' => $files['name'][$i],
                        'type' => $files['type'][$i],
                        'tmp_name' => $files['tmp_name'][$i],
                        'error' => $files['error'][$i],
                        'size' => $files['size'][$i]
                    ];

                    $config['file_name'] = time() . '_gallery_' . $i . '_' . $files['name'][$i];
                    $this->upload->initialize($config);

                    if ($this->upload->do_upload('gallery_image')) {
                        $upload_data = $this->upload->data();
                        $gallery_images[] = $upload_data['file_name'];
                    }
                }
            }

            if (!empty($gallery_images)) {
                $product_data['gallery_images'] = json_encode($gallery_images);
            }
        }

        $product_id = $this->Store_model->create_product($product_data);

        if ($product_id) {
            // Update sitemap if product is active
            if ($product_data['status'] === 'active') {
                $this->load->library('sitemap_manager');

                // Get complete product data with all fields including timestamps
                $complete_product = $this->Store_model->get_product_by_id($product_id);
                if ($complete_product) {
                    $this->sitemap_manager->add_product($complete_product);
                }
            }

            // Handle product files (both upload and URL)
            $this->_handle_product_files($product_id);

            echo json_encode(['status' => 'success', 'message' => 'Product created successfully', 'product_id' => $product_id]);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to create product']);
        }
    }

    /**
     * Display edit product form
     */
    public function edit_store_product($id)
    {
        $data['title'] = 'Edit Product';
        $data['product'] = $this->Store_model->get_product_by_id($id);
        $data['categories'] = $this->Store_model->get_all_categories();
        $data['product_files'] = $this->Store_model->get_product_files_enhanced($id);

        if (!$data['product']) {
            redirect('admin/store_products');
        }

        $this->load->view('admin/edit_store_product', $data);
    }

    /**
     * Update product
     */
    public function update_store_product($product_id = null)
    {
        $this->output->set_content_type('application/json');

        // Get product ID from URL parameter or POST data
        if (!$product_id) {
            $product_id = $this->input->post('product_id');
        }

        if (!$product_id) {
            echo json_encode(['status' => 'error', 'message' => 'Product ID is required']);
            return;
        }

        $product = $this->Store_model->get_product_by_id($product_id);

        if (!$product) {
            echo json_encode(['status' => 'error', 'message' => 'Product not found']);
            return;
        }

        $product_data = [
            'title' => $this->input->post('title'),
            'slug' => $this->input->post('slug') ?: $this->Store_model->generate_slug($this->input->post('title')),
            'description' => $this->input->post('description'),
            'short_description' => $this->input->post('short_description'),
            'category_id' => $this->input->post('category_id'),
            'price' => $this->input->post('price'),
            'discount_price' => $this->input->post('discount_price') ?: null,
            'demo_url' => $this->input->post('demo_url'),
            'technologies' => $this->input->post('technologies'),
            'features' => $this->input->post('features'),
            'requirements' => $this->input->post('requirements'),
            'file_size' => $this->input->post('file_size'),
            'version' => $this->input->post('version'),
            'status' => $this->input->post('status'),
            'featured' => $this->input->post('featured') ? 1 : 0
        ];

        // Handle featured image upload
        if (isset($_FILES['featured_image']) && !empty($_FILES['featured_image']['name'])) {
            $upload_path = './uploads/store/products/';

            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'jpg|jpeg|png|gif';
            $config['max_size'] = 5120; // 5MB
            $config['file_name'] = time() . '_' . $_FILES['featured_image']['name'];

            $this->upload->initialize($config);

            if ($this->upload->do_upload('featured_image')) {
                // Delete old image
                if ($product['featured_image'] && file_exists($upload_path . $product['featured_image'])) {
                    unlink($upload_path . $product['featured_image']);
                }

                $upload_data = $this->upload->data();
                $product_data['featured_image'] = $upload_data['file_name'];
            } else {
                echo json_encode(['status' => 'error', 'message' => $this->upload->display_errors()]);
                return;
            }
        }

        // Handle gallery images upload
        if (isset($_FILES['gallery_images']) && !empty($_FILES['gallery_images']['name'][0])) {
            $gallery_images = [];
            $upload_path = './uploads/store/products/';

            if (!is_dir($upload_path)) {
                mkdir($upload_path, 0755, true);
            }

            $config['upload_path'] = $upload_path;
            $config['allowed_types'] = 'jpg|jpeg|png|gif|webp';
            $config['max_size'] = 5120; // 5MB

            $files = $_FILES['gallery_images'];
            for ($i = 0; $i < count($files['name']); $i++) {
                if (!empty($files['name'][$i])) {
                    $_FILES['gallery_image'] = [
                        'name' => $files['name'][$i],
                        'type' => $files['type'][$i],
                        'tmp_name' => $files['tmp_name'][$i],
                        'error' => $files['error'][$i],
                        'size' => $files['size'][$i]
                    ];

                    $config['file_name'] = time() . '_gallery_' . $i . '_' . $files['name'][$i];
                    $this->upload->initialize($config);

                    if ($this->upload->do_upload('gallery_image')) {
                        $upload_data = $this->upload->data();
                        $gallery_images[] = $upload_data['file_name'];
                    }
                }
            }

            if (!empty($gallery_images)) {
                // Delete old gallery images
                if ($product['gallery_images']) {
                    $old_gallery_images = json_decode($product['gallery_images'], true);
                    if ($old_gallery_images) {
                        foreach ($old_gallery_images as $image) {
                            if (file_exists('./uploads/store/products/' . $image)) {
                                unlink('./uploads/store/products/' . $image);
                            }
                        }
                    }
                }
                $product_data['gallery_images'] = json_encode($gallery_images);
            }
        }

        try {
            $result = $this->Store_model->update_product($product_id, $product_data);

            if ($result) {
                // Update sitemap based on status changes
                $this->load->library('sitemap_manager');

                // Get updated product data with all fields including timestamps
                $updated_product = $this->Store_model->get_product_by_id($product_id);
                if ($updated_product) {
                    $this->sitemap_manager->update_product($product, $updated_product);
                }

                // Handle product files (both upload and URL)
                $this->_handle_product_files($product_id);

                echo json_encode(['status' => 'success', 'message' => 'Product updated successfully']);
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Failed to update product. Please check the data and try again.']);
            }
        } catch (Exception $e) {
            log_message('error', 'Admin update_store_product exception: ' . $e->getMessage());
            echo json_encode(['status' => 'error', 'message' => 'An unexpected error occurred while updating the product.']);
        }
    }

    /**
     * Delete product
     */
    public function delete_store_product($id)
    {
        $product = $this->Store_model->get_product_by_id($id);

        if ($product) {
            // Remove from sitemap if it was active
            if ($product['status'] === 'active') {
                $this->load->library('sitemap_manager');
                $this->sitemap_manager->remove_product($product);
            }

            // Delete featured image
            if ($product['featured_image'] && file_exists('./uploads/store/products/' . $product['featured_image'])) {
                unlink('./uploads/store/products/' . $product['featured_image']);
            }

            // Delete gallery images
            if ($product['gallery_images']) {
                $gallery_images = json_decode($product['gallery_images'], true);
                if ($gallery_images) {
                    foreach ($gallery_images as $image) {
                        if (file_exists('./uploads/store/products/' . $image)) {
                            unlink('./uploads/store/products/' . $image);
                        }
                    }
                }
            }

            $result = $this->Store_model->delete_product($id);
            echo json_encode(['status' => $result ? 'success' : 'error']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Product not found']);
        }
    }

    /**
     * Upload product files
     */
    public function upload_product_files()
    {
        $this->output->set_content_type('application/json');

        $product_id = $this->input->post('product_id');

        if (!$product_id) {
            echo json_encode(['status' => 'error', 'message' => 'Product ID is required']);
            return;
        }

        $product = $this->Store_model->get_product_by_id($product_id);
        if (!$product) {
            echo json_encode(['status' => 'error', 'message' => 'Product not found']);
            return;
        }

        if (!isset($_FILES['product_files']) || empty($_FILES['product_files']['name'][0])) {
            echo json_encode(['status' => 'error', 'message' => 'No files selected']);
            return;
        }

        $upload_path = './uploads/store/files/';
        if (!is_dir($upload_path)) {
            mkdir($upload_path, 0755, true);
        }

        $config['upload_path'] = $upload_path;
        $config['allowed_types'] = 'zip|rar|7z|tar|gz|pdf|doc|docx|txt|sql|json|xml|csv';
        $config['max_size'] = 102400; // 100MB

        $uploaded_files = [];
        $errors = [];

        $files = $_FILES['product_files'];
        for ($i = 0; $i < count($files['name']); $i++) {
            if (!empty($files['name'][$i])) {
                $_FILES['product_file'] = [
                    'name' => $files['name'][$i],
                    'type' => $files['type'][$i],
                    'tmp_name' => $files['tmp_name'][$i],
                    'error' => $files['error'][$i],
                    'size' => $files['size'][$i]
                ];

                $config['file_name'] = time() . '_' . $product_id . '_' . $files['name'][$i];
                $this->upload->initialize($config);

                if ($this->upload->do_upload('product_file')) {
                    $upload_data = $this->upload->data();

                    // Determine if it's a ZIP archive
                    $is_zip = in_array(strtolower($upload_data['file_ext']), ['.zip', '.rar', '.7z']);

                    $file_data = [
                        'product_id' => $product_id,
                        'storage_type' => 'upload',
                        'file_name' => $upload_data['file_name'],
                        'original_name' => $upload_data['orig_name'],
                        'file_path' => 'uploads/store/files/' . $upload_data['file_name'],
                        'file_type' => $is_zip ? 'zip_archive' : ($this->input->post('file_types')[$i] ?? 'source_code'),
                        'file_size' => $upload_data['file_size'] * 1024, // Convert to bytes
                        'is_zip_archive' => $is_zip ? 1 : 0
                    ];

                    if ($this->Store_model->add_product_file($file_data)) {
                        $uploaded_files[] = $upload_data['orig_name'];
                    }
                } else {
                    $errors[] = $files['name'][$i] . ': ' . $this->upload->display_errors('', '');
                }
            }
        }

        if (!empty($uploaded_files)) {
            $message = 'Files uploaded successfully: ' . implode(', ', $uploaded_files);
            if (!empty($errors)) {
                $message .= '. Errors: ' . implode(', ', $errors);
            }
            echo json_encode(['status' => 'success', 'message' => $message]);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to upload files: ' . implode(', ', $errors)]);
        }
    }

    /**
     * Delete product file
     */
    public function delete_product_file($file_id)
    {
        $file = $this->Store_model->get_file_by_id($file_id);

        if ($file) {
            // Delete physical file
            if (file_exists(FCPATH . $file['file_path'])) {
                unlink(FCPATH . $file['file_path']);
            }

            $result = $this->Store_model->delete_product_file($file_id);
            echo json_encode(['status' => $result ? 'success' : 'error']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'File not found']);
        }
    }

    /**
     * Display store categories management
     */
    public function store_categories()
    {
        $data['title'] = 'Store Categories Management';
        $data['categories'] = $this->Store_model->get_all_categories();
        $this->load->view('admin/store_categories', $data);
    }

    /**
     * Save store category
     */
    public function save_store_category()
    {
        $data = [
            'name' => $this->input->post('name'),
            'description' => $this->input->post('description'),
            'status' => $this->input->post('status') ?: 'active'
        ];

        // Let the model handle slug generation
        $result = $this->Store_model->create_category($data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Update store category
     */
    public function update_store_category($id)
    {
        $data = [
            'name' => $this->input->post('name'),
            'slug' => $this->input->post('slug'),
            'description' => $this->input->post('description'),
            'status' => $this->input->post('status')
        ];

        $result = $this->Store_model->update_category($id, $data);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Delete store category
     */
    public function delete_store_category($id)
    {
        $result = $this->Store_model->delete_category($id);
        echo json_encode(['status' => $result ? 'success' : 'error']);
    }

    /**
     * Display store orders management
     */
    public function store_orders()
    {
        $data['title'] = 'Store Orders Management';
        $data['orders'] = $this->Store_model->get_all_orders();
        $this->load->view('admin/store_orders', $data);
    }

    /**
     * Get order details for modal display
     */
    public function get_order_details($order_id)
    {
        $this->output->set_content_type('application/json');

        if (!$order_id) {
            echo json_encode(['status' => 'error', 'message' => 'Order ID is required']);
            return;
        }

        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);

        if (!$order) {
            echo json_encode(['status' => 'error', 'message' => 'Order not found']);
            return;
        }

        // Generate HTML for order details
        $html = $this->_generate_order_details_html($order);

        echo json_encode([
            'status' => 'success',
            'html' => $html
        ]);
    }

    /**
     * Generate HTML for order details modal
     */
    private function _generate_order_details_html($order)
    {
        $html = '<div class="order-details">';

        // Order Information
        $html .= '<div class="row mb-4">';
        $html .= '<div class="col-md-6">';
        $html .= '<h6 class="text-primary mb-3">Order Information</h6>';
        $html .= '<table class="table table-sm table-borderless">';
        $html .= '<tr><td><strong>Order Number:</strong></td><td>' . htmlspecialchars($order['order_number']) . '</td></tr>';
        $html .= '<tr><td><strong>Order Date:</strong></td><td>' . date('F j, Y, g:i a', strtotime($order['created_at'])) . '</td></tr>';
        $html .= '<tr><td><strong>Payment Method:</strong></td><td>' . ucfirst($order['payment_method']) . '</td></tr>';
        $html .= '<tr><td><strong>Payment Status:</strong></td><td><span class="badge badge-' . ($order['payment_status'] == 'completed' ? 'success' : ($order['payment_status'] == 'pending' ? 'warning' : 'danger')) . '">' . ucfirst($order['payment_status']) . '</span></td></tr>';
        $html .= '<tr><td><strong>Order Status:</strong></td><td><span class="badge badge-' . ($order['order_status'] == 'completed' ? 'success' : ($order['order_status'] == 'processing' ? 'info' : 'secondary')) . '">' . ucfirst($order['order_status']) . '</span></td></tr>';
        if (!empty($order['transaction_id'])) {
            $html .= '<tr><td><strong>Transaction ID:</strong></td><td>' . htmlspecialchars($order['transaction_id']) . '</td></tr>';
        }
        if (!empty($order['razorpay_payment_id'])) {
            $html .= '<tr><td><strong>Razorpay Payment ID:</strong></td><td>' . htmlspecialchars($order['razorpay_payment_id']) . '</td></tr>';
        }
        $html .= '</table>';
        $html .= '</div>';

        // Customer Information
        $html .= '<div class="col-md-6">';
        $html .= '<h6 class="text-primary mb-3">Customer Information</h6>';
        $html .= '<table class="table table-sm table-borderless">';
        $html .= '<tr><td><strong>Name:</strong></td><td>' . htmlspecialchars($order['first_name'] . ' ' . $order['last_name']) . '</td></tr>';
        $html .= '<tr><td><strong>Email:</strong></td><td>' . htmlspecialchars($order['email']) . '</td></tr>';
        if (!empty($order['phone'])) {
            $html .= '<tr><td><strong>Phone:</strong></td><td>' . htmlspecialchars($order['phone']) . '</td></tr>';
        }
        $html .= '</table>';
        $html .= '</div>';
        $html .= '</div>';

        // Product Information
        $html .= '<div class="row mb-4">';
        $html .= '<div class="col-12">';
        $html .= '<h6 class="text-primary mb-3">Product Information</h6>';
        $html .= '<table class="table table-sm table-borderless">';
        $html .= '<tr><td><strong>Product:</strong></td><td>' . htmlspecialchars($order['product_title']) . '</td></tr>';
        if (!empty($order['product_slug'])) {
            $html .= '<tr><td><strong>Product URL:</strong></td><td><a href="' . base_url('store/product/' . $order['product_slug']) . '" target="_blank">' . base_url('store/product/' . $order['product_slug']) . '</a></td></tr>';
        }
        $html .= '</table>';
        $html .= '</div>';
        $html .= '</div>';

        // Pricing Information
        $html .= '<div class="row mb-4">';
        $html .= '<div class="col-12">';
        $html .= '<h6 class="text-primary mb-3">Pricing Details</h6>';
        $html .= '<table class="table table-sm">';
        $html .= '<tr><td><strong>Product Price:</strong></td><td class="text-right">₹' . number_format($order['price'], 2) . '</td></tr>';

        // Calculate tax breakdown for display (18% GST)
        $base_amount = $order['price'];
        $tax_rate = 18.0;
        $tax_amount = round($base_amount * ($tax_rate / 100), 2);
        $total_amount = $base_amount + $tax_amount;

        $html .= '<tr><td><strong>Base Amount:</strong></td><td class="text-right">₹' . number_format($base_amount, 2) . '</td></tr>';
        $html .= '<tr><td><strong>GST (18%):</strong></td><td class="text-right">₹' . number_format($tax_amount, 2) . '</td></tr>';
        $html .= '<tr class="table-active"><td><strong>Total Amount (with GST):</strong></td><td class="text-right"><strong>₹' . number_format($total_amount, 2) . '</strong></td></tr>';
        $html .= '</table>';
        $html .= '</div>';
        $html .= '</div>';

        // Download Information (if applicable)
        if ($order['payment_status'] == 'completed') {
            $html .= '<div class="row">';
            $html .= '<div class="col-12">';
            $html .= '<h6 class="text-primary mb-3">Download Information</h6>';
            $html .= '<table class="table table-sm table-borderless">';
            if (!empty($order['download_expires_at'])) {
                $html .= '<tr><td><strong>Download Expires:</strong></td><td>' . date('F j, Y, g:i a', strtotime($order['download_expires_at'])) . '</td></tr>';
            }
            $html .= '<tr><td><strong>Download Link:</strong></td><td><a href="' . base_url('admin/view_order_downloads/' . $order['id']) . '" target="_blank" class="btn btn-sm btn-success">View Downloads</a></td></tr>';
            $html .= '</table>';
            $html .= '</div>';
            $html .= '</div>';
        }

        $html .= '</div>';

        return $html;
    }

    /**
     * Admin view for order downloads and invoice
     */
    public function view_order_downloads($order_id)
    {
        if (!$order_id) {
            $this->session->set_flashdata('error', 'Order ID is required.');
            redirect('admin/store_orders');
        }

        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);

        if (!$order) {
            $this->session->set_flashdata('error', 'Order not found.');
            redirect('admin/store_orders');
        }

        $data['title'] = 'Order Downloads - ' . $order['order_number'];
        $data['order'] = $order;
        $data['product_files'] = $this->Store_model->get_product_files_enhanced($order['product_id']);
        $data['download_history'] = $this->Store_model->get_download_history($order['user_id'], $order['product_id']);

        $this->load->view('admin/order_downloads', $data);
    }

    /**
     * Generate and view invoice for store order
     */
    public function view_store_invoice($order_id)
    {
        if (!$order_id) {
            show_error('Order ID is required', 400);
        }

        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);

        if (!$order) {
            show_error('Order not found', 404);
        }

        $data = [
            'order' => $order,
            'order_id' => $order_id
        ];

        $this->load->view('admin/store_invoice', $data);
    }

    /**
     * Admin download file for any order
     */
    public function download_file($order_id, $file_id)
    {
        if (!$order_id || !$file_id) {
            show_error('Order ID and File ID are required', 400);
        }

        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);

        if (!$order) {
            show_error('Order not found', 404);
        }

        // Only allow download for completed payments
        if ($order['payment_status'] != 'completed') {
            show_error('Payment not completed', 403);
        }

        // Check if download access has expired
        if ($order['download_expires_at'] && strtotime($order['download_expires_at']) < time()) {
            show_error('Download access has expired', 403);
        }

        // Get file details
        $file = $this->Store_model->get_file_by_id($file_id);

        if (!$file || $file['product_id'] != $order['product_id']) {
            show_error('File not found', 404);
        }

        // Log admin download
        $download_data = [
            'order_id' => $order_id,
            'user_id' => $order['user_id'], // Log as the original user
            'product_id' => $order['product_id'],
            'file_id' => $file_id,
            'download_token' => bin2hex(random_bytes(16)),
            'ip_address' => $this->input->ip_address(),
            'user_agent' => 'Admin Download: ' . $this->input->user_agent()
        ];

        $this->Store_model->log_download($download_data);

        // Handle different storage types
        if (isset($file['storage_type']) && $file['storage_type'] === 'url') {
            // For external URLs, redirect to the external file
            if (!empty($file['external_url'])) {
                // Get direct download URL (handles Google Drive, Dropbox, etc.)
                $download_url = $this->Store_model->get_direct_download_url($file['external_url']);

                // Log the download and redirect
                redirect($download_url);
            } else {
                show_error('External URL not found', 404);
            }
        } else {
            // Handle local file uploads (existing functionality)
            $file_path = FCPATH . $file['file_path'];

            if (!file_exists($file_path)) {
                show_error('File not found on server', 404);
            }

            // Force download
            $this->load->helper('download');
            force_download($file['original_name'], file_get_contents($file_path));
        }
    }

    /**
     * Helper method to handle product files (both upload and URL)
     */
    private function _handle_product_files($product_id)
    {
        $results = ['uploaded' => [], 'urls_added' => [], 'errors' => []];

        // Get file handling method
        $file_method = $this->input->post('file_method'); // 'upload' or 'url'

        if ($file_method === 'upload') {
            // Handle file uploads
            if (isset($_FILES['product_files']) && !empty($_FILES['product_files']['name'][0])) {
                $upload_results = $this->_upload_product_files($product_id);
                $results['uploaded'] = $upload_results['uploaded'];
                $results['errors'] = array_merge($results['errors'], $upload_results['errors']);
            }
        } elseif ($file_method === 'url') {
            // Handle URL inputs
            $file_urls = $this->input->post('file_urls');
            $file_names = $this->input->post('file_names');
            $file_types = $this->input->post('file_types');

            if (!empty($file_urls) && is_array($file_urls)) {
                for ($i = 0; $i < count($file_urls); $i++) {
                    if (!empty($file_urls[$i])) {
                        $url = trim($file_urls[$i]);
                        $name = !empty($file_names[$i]) ? trim($file_names[$i]) : basename($url);
                        $type = !empty($file_types[$i]) ? $file_types[$i] : 'source_code';

                        if ($this->Store_model->add_product_file_from_url($product_id, $url, $name, $type)) {
                            $results['urls_added'][] = $name;
                        } else {
                            $results['errors'][] = "Failed to add URL: $url";
                        }
                    }
                }
            }
        }

        return $results;
    }

    /**
     * Helper method to upload product files (legacy support)
     */
    private function _upload_product_files($product_id)
    {
        $upload_path = './uploads/store/files/';
        if (!is_dir($upload_path)) {
            mkdir($upload_path, 0755, true);
        }

        $config['upload_path'] = $upload_path;
        $config['allowed_types'] = 'zip|rar|7z|tar|gz|pdf|doc|docx|txt|sql|json|xml|csv';
        $config['max_size'] = 102400; // 100MB

        $uploaded_files = [];
        $errors = [];

        $files = $_FILES['product_files'];
        for ($i = 0; $i < count($files['name']); $i++) {
            if (!empty($files['name'][$i])) {
                $_FILES['product_file'] = [
                    'name' => $files['name'][$i],
                    'type' => $files['type'][$i],
                    'tmp_name' => $files['tmp_name'][$i],
                    'error' => $files['error'][$i],
                    'size' => $files['size'][$i]
                ];

                $config['file_name'] = time() . '_' . $product_id . '_' . $files['name'][$i];
                $this->upload->initialize($config);

                if ($this->upload->do_upload('product_file')) {
                    $upload_data = $this->upload->data();

                    // Determine if it's a ZIP archive
                    $is_zip = in_array(strtolower($upload_data['file_ext']), ['.zip', '.rar', '.7z']);

                    $file_data = [
                        'product_id' => $product_id,
                        'storage_type' => 'upload',
                        'file_name' => $upload_data['file_name'],
                        'original_name' => $upload_data['orig_name'],
                        'file_path' => 'uploads/store/files/' . $upload_data['file_name'],
                        'file_type' => $is_zip ? 'zip_archive' : 'source_code',
                        'file_size' => $upload_data['file_size'] * 1024, // Convert to bytes
                        'is_zip_archive' => $is_zip ? 1 : 0
                    ];

                    if ($this->Store_model->add_product_file($file_data)) {
                        $uploaded_files[] = $upload_data['orig_name'];
                    }
                } else {
                    $errors[] = $files['name'][$i] . ': ' . $this->upload->display_errors('', '');
                }
            }
        }

        return ['uploaded' => $uploaded_files, 'errors' => $errors];
    }

    /**
     * Add product file from URL
     */
    public function add_product_file_url()
    {
        $this->output->set_content_type('application/json');

        $product_id = $this->input->post('product_id');
        $file_url = $this->input->post('file_url');
        $file_name = $this->input->post('file_name');
        $file_type = $this->input->post('file_type') ?: 'source_code';

        if (!$product_id) {
            echo json_encode(['status' => 'error', 'message' => 'Product ID is required']);
            return;
        }

        if (!$file_url) {
            echo json_encode(['status' => 'error', 'message' => 'File URL is required']);
            return;
        }

        if (!$file_name) {
            $file_name = basename($file_url);
        }

        $product = $this->Store_model->get_product_by_id($product_id);
        if (!$product) {
            echo json_encode(['status' => 'error', 'message' => 'Product not found']);
            return;
        }

        if ($this->Store_model->add_product_file_from_url($product_id, $file_url, $file_name, $file_type)) {
            echo json_encode(['status' => 'success', 'message' => 'File URL added successfully']);
        } else {
            echo json_encode(['status' => 'error', 'message' => 'Failed to add file URL']);
        }
    }

    /**
     * Remove gallery image
     */
    public function remove_gallery_image()
    {
        $this->output->set_content_type('application/json');

        $product_id = $this->input->post('product_id');
        $image_name = $this->input->post('image_name');
        $image_index = $this->input->post('image_index');

        if (!$product_id || !$image_name) {
            echo json_encode(['status' => 'error', 'message' => 'Missing required parameters']);
            return;
        }

        $product = $this->Store_model->get_product_by_id($product_id);
        if (!$product) {
            echo json_encode(['status' => 'error', 'message' => 'Product not found']);
            return;
        }

        if ($product['gallery_images']) {
            $gallery_images = json_decode($product['gallery_images'], true);

            if ($gallery_images && is_array($gallery_images)) {
                // Remove the image from array
                $gallery_images = array_filter($gallery_images, function($img) use ($image_name) {
                    return $img !== $image_name;
                });

                // Re-index array
                $gallery_images = array_values($gallery_images);

                // Update database
                $update_data = ['gallery_images' => !empty($gallery_images) ? json_encode($gallery_images) : null];
                $result = $this->Store_model->update_product($product_id, $update_data);

                if ($result) {
                    // Delete physical file
                    $file_path = './uploads/store/products/' . $image_name;
                    if (file_exists($file_path)) {
                        unlink($file_path);
                    }

                    echo json_encode(['status' => 'success', 'message' => 'Gallery image removed successfully']);
                } else {
                    echo json_encode(['status' => 'error', 'message' => 'Failed to update database']);
                }
            } else {
                echo json_encode(['status' => 'error', 'message' => 'Invalid gallery images data']);
            }
        } else {
            echo json_encode(['status' => 'error', 'message' => 'No gallery images found']);
        }
    }

    // ==================== 2FA Management Methods ====================

    // ==================== ArknoxMonitor URL Assignment ====================

    public function assign_monitor_url($user_id)
    {
        $this->output->set_content_type('application/json');

        $url    = trim((string) $this->input->post('monitor_api_url'));
        $secret = trim((string) $this->input->post('monitor_api_secret'));

        // Basic URL validation
        if ($url !== '' && !filter_var($url, FILTER_VALIDATE_URL)) {
            $this->output->set_output(json_encode(['status' => 'error', 'message' => 'Invalid URL format']));
            return;
        }

        $this->User_model->set_monitor_api_url($user_id, $url);
        $this->User_model->set_monitor_api_secret($user_id, $secret);

        $this->output->set_output(json_encode(['status' => 'success', 'message' => 'Monitor URL and secret assigned successfully']));
    }

    public function get_monitor_url($user_id)
    {
        $this->output->set_content_type('application/json');
        $url    = $this->User_model->get_monitor_api_url($user_id);
        $secret = $this->User_model->get_monitor_api_secret($user_id);
        $this->output->set_output(json_encode([
            'status'          => 'success',
            'monitor_api_url' => $url ?: '',
            'monitor_api_secret' => $secret ? str_repeat('*', max(0, strlen($secret) - 4)) . substr($secret, -4) : '',
        ]));
    }

    // GET admin/monitor_proxy/{user_id}?ep=health|invoice|usage&year=&month=
    // Server-side proxy so the browser avoids CORS issues calling client sites.
    public function monitor_proxy($user_id)
    {
        $this->output->set_content_type('application/json');

        $base_url = $this->User_model->get_monitor_api_url($user_id);
        if (!$base_url) {
            $this->output->set_status_header(404);
            $this->output->set_output(json_encode(['error' => 'No monitor URL configured for this client']));
            return;
        }

        $secret = $this->User_model->get_monitor_api_secret($user_id);

        $ep     = $this->input->get('ep') ?: 'health';
        $year   = (int) $this->input->get('year')  ?: (int) date('Y');
        $month  = (int) $this->input->get('month') ?: (int) date('n');
        $days   = (int) $this->input->get('days')  ?: 30;

        // Build the target URL
        $target = rtrim($base_url, '/') . '/' . ltrim($ep, '/');
        if (in_array($ep, ['invoice', 'usage', 'r2/estimate', 'redis/usage'], true)) {
            $target .= '?year=' . $year . '&month=' . $month;
        } elseif ($ep === 'usage/daily') {
            $target .= '?days=' . $days;
        }

        $headers = ['Accept: application/json'];
        if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;

        $ch = curl_init($target);
        curl_setopt_array($ch, [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 10,
            CURLOPT_SSL_VERIFYPEER => false,
            CURLOPT_HTTPHEADER     => $headers,
        ]);
        $response = curl_exec($ch);
        $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $error    = curl_error($ch);
        curl_close($ch);

        if ($error || $response === false) {
            $this->output->set_status_header(503);
            $this->output->set_output(json_encode(['error' => 'Cannot reach monitor: ' . $error]));
            return;
        }

        $this->output->set_status_header($httpCode ?: 200);
        $this->output->set_output($response);
    }

    // POST admin/monitor_action/{user_id}  body: action=mark-paid&year=&month=
    public function monitor_action($user_id)
    {
        $this->output->set_content_type('application/json');

        $base_url = $this->User_model->get_monitor_api_url($user_id);
        if (!$base_url) {
            $this->output->set_status_header(404);
            $this->output->set_output(json_encode(['error' => 'No monitor URL configured for this client']));
            return;
        }

        $secret = $this->User_model->get_monitor_api_secret($user_id);

        $action = $this->input->post('action');
        $year   = (int) $this->input->post('year');
        $month  = (int) $this->input->post('month');

        if (!in_array($action, ['mark-paid', 'mark-unpaid', 'generate'])) {
            $this->output->set_status_header(400);
            $this->output->set_output(json_encode(['error' => 'Invalid action']));
            return;
        }

        $target  = rtrim($base_url, '/') . '/invoice/' . $action;
        $payload = json_encode(['year' => $year, 'month' => $month]);
        $headers = ['Content-Type: application/json', 'Accept: application/json'];
        if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;

        $ch = curl_init($target);
        curl_setopt_array($ch, [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 10,
            CURLOPT_SSL_VERIFYPEER => false,
            CURLOPT_POST           => true,
            CURLOPT_POSTFIELDS     => $payload,
            CURLOPT_HTTPHEADER     => $headers,
        ]);
        $response = curl_exec($ch);
        $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $error    = curl_error($ch);
        curl_close($ch);

        if ($error || $response === false) {
            $this->output->set_status_header(503);
            $this->output->set_output(json_encode(['error' => 'Cannot reach monitor: ' . $error]));
            return;
        }

        $this->output->set_status_header($httpCode ?: 200);
        $this->output->set_output($response);
    }

    // ── CreativLab site monitoring (JSON endpoints for users.php AJAX) ────────

    // GET admin/creativlab_monitor_data?year=&month=
    public function creativlab_monitor_data()
    {
        $this->output->set_content_type('application/json');
        $this->load->library('Creativlab_monitor');

        $year  = (int) ($this->input->get('year')  ?: date('Y'));
        $month = (int) ($this->input->get('month') ?: date('n'));

        $this->output->set_output(json_encode([
            'health'   => $this->creativlab_monitor->health(),
            'invoice'  => $this->creativlab_monitor->invoice($year, $month),
            'invoices' => $this->creativlab_monitor->invoices(),
            'r2'       => $this->creativlab_monitor->r2_estimate($year, $month),
            'redis'    => $this->creativlab_monitor->redis_usage($year, $month),
            'usage'    => $this->creativlab_monitor->usage($year, $month),
        ]));
    }

    // POST admin/creativlab_monitor_action  body: action=mark-paid|mark-unpaid&year=&month=
    public function creativlab_monitor_action()
    {
        $this->output->set_content_type('application/json');
        $this->load->library('Creativlab_monitor');

        $action = $this->input->post('action');
        $year   = (int) $this->input->post('year');
        $month  = (int) $this->input->post('month');

        if ($action === 'mark-paid') {
            $result = $this->creativlab_monitor->mark_paid($year, $month);
        } elseif ($action === 'mark-unpaid') {
            $result = $this->creativlab_monitor->mark_unpaid($year, $month);
        } elseif ($action === 'generate') {
            $result = $this->creativlab_monitor->generate_invoice($year, $month);
        } else {
            $this->output->set_status_header(400);
            $this->output->set_output(json_encode(['error' => 'Invalid action']));
            return;
        }

        $this->output->set_output(json_encode($result));
    }

}