<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Cron Test Controller
 *
 * This controller provides a testing interface for cron jobs
 */
class CronTest extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->database();
        $this->load->model('Cron_model');
        $this->load->model('User_model');
        $this->load->helper('url');
        $this->load->helper('form');
        $this->load->helper('date');
        $this->load->helper('mail');
        $this->load->helper('sms');
        $this->load->helper('layout');
        $this->load->library('session');
        $this->load->library('form_validation');
        $this->load->library('sms_lib');
    }

    private function _render_admin($view, $data = array()) {
        if (!isset($data['title'])) {
            $data['title'] = 'Admin Panel | ARknox';
        }

        clear_sections();
        $content = $this->load->view($view, $data, true);

        $layout_data = array_merge($data, array(
            'content' => get_content() ?: $content,
            'additional_css' => get_css(),
            'additional_js' => get_js(),
        ));

        $this->load->view('admin/master_layout', $layout_data);
    }

    /**
     * Main testing interface
     */
    public function index() {
        $data['recent_logs'] = $this->Cron_model->get_recent_logs(5);

        $data['title'] = 'Cron Job Testing Area';
        $this->_render_admin('admin/cron_test', $data);
    }

    /**
     * View a specific log
     */
    public function view_log($log_id) {
        // Get the log
        $log = $this->Cron_model->get_log_by_id($log_id);

        $data['log'] = $log;
        $data['title'] = 'View Cron Log';
        $this->_render_admin('admin/view_cron_log', $data);
    }

    /**
     * Delete a specific log
     */
    public function delete_log($log_id) {
        // Check if the log exists
        $log = $this->Cron_model->get_log_by_id($log_id);

        // Delete the log
        $result = $this->Cron_model->delete_log($log_id);

        redirect('crontest');
    }

    /**
     * Send test payment reminder email via form submission
     */
    public function send_test_payment_reminder() {
        // Set form validation rules
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email');
        $this->form_validation->set_rules('user_id', 'User ID', 'integer');

        if ($this->form_validation->run() == FALSE) {
            $this->session->set_flashdata('error', 'Please enter a valid email address.');
        } else {
            $email = $this->input->post('email');
            $user_id = $this->input->post('user_id');

            try {
                // Check if email is provided
                if (empty($email)) {
                    $this->session->set_flashdata('error', 'No email address provided for test.');
                    redirect('crontest');
                    return;
                }

                // If user_id is not provided, use a test user with sample data
                if (empty($user_id)) {
                    // Create sample pending payment data
                    $pending_payments = [
                        [
                            'project_name' => 'Sample Project',
                            'label' => 'Phase 1 Payment',
                            'payment_date' => date('Y-m-d', strtotime('+2 days')),
                            'amount' => '5000',
                            'currency' => '₹',
                            'payment_status' => 'pending'
                        ],
                        [
                            'project_name' => 'Sample Project',
                            'label' => 'Phase 2 Payment',
                            'payment_date' => date('Y-m-d', strtotime('+15 days')),
                            'amount' => '7500',
                            'currency' => '₹',
                            'payment_status' => 'pending'
                        ]
                    ];

                    $data = [
                        'first_name' => 'Test',
                        'last_name' => 'User',
                        'pending_payments' => $pending_payments,
                        'base_url' => base_url()
                    ];
                } else {
                    // Get user details
                    $user = $this->db->get_where('users', ['id' => $user_id])->row_array();

                    if (empty($user)) {
                        $this->session->set_flashdata('error', "User not found with ID $user_id.");
                        redirect('crontest');
                        return;
                    }

                    // Get detailed pending payment information for this user
                    $pending_payments = $this->User_model->get_detailed_pending_payments($user_id);

                    if (empty($pending_payments)) {
                        $this->session->set_flashdata('error', "No pending payments found for user with ID $user_id.");
                        redirect('crontest');
                        return;
                    }

                    $data = [
                        'first_name' => $user['first_name'],
                        'last_name' => $user['last_name'],
                        'pending_payments' => $pending_payments,
                        'base_url' => base_url()
                    ];
                }

                // Prepare email subject
                $subject = "Test Payment Reminder";

                // Send email using the template
                if (send_template_mail($email, $subject, 'emails/pending_payment_reminder', $data, 'Arknox Technology')) {
                    $this->session->set_flashdata('success', "Test payment reminder email sent successfully to $email");
                } else {
                    $this->session->set_flashdata('error', 'Failed to send test payment reminder email');
                }
            } catch (Exception $e) {
                log_message('error', 'Exception in send_test_payment_reminder: ' . $e->getMessage());
                $this->session->set_flashdata('error', 'Error: ' . $e->getMessage());
            }
        }

        redirect('crontest');
    }

    /**
     * Send test SMS payment reminder via form submission
     */
    public function send_test_sms_reminder() {
        // Set form validation rules
        $this->form_validation->set_rules('phone', 'Phone Number', 'required');
        $this->form_validation->set_rules('user_id', 'User ID', 'integer');

        if ($this->form_validation->run() == FALSE) {
            $this->session->set_flashdata('error', 'Please enter a valid phone number.');
        } else {
            $phone = $this->input->post('phone');
            $user_id = $this->input->post('user_id');

            try {
                // Check if phone is provided
                if (empty($phone)) {
                    $this->session->set_flashdata('error', 'No phone number provided for test.');
                    redirect('crontest');
                    return;
                }

                // If user_id is not provided, use test data
                if (empty($user_id)) {
                    // Create sample pending payment data
                    $pending_payments = [
                        [
                            'project_name' => 'Sample Project',
                            'label' => 'Phase 1 Payment',
                            'payment_date' => date('Y-m-d', strtotime('+2 days')),
                            'amount' => '5000',
                            'currency' => '₹',
                            'payment_status' => 'pending'
                        ],
                        [
                            'project_name' => 'Sample Project',
                            'label' => 'Phase 2 Payment',
                            'payment_date' => date('Y-m-d', strtotime('+15 days')),
                            'amount' => '7500',
                            'currency' => '₹',
                            'payment_status' => 'pending'
                        ]
                    ];

                    $user_data = [
                        'id' => 'test',
                        'first_name' => 'Test',
                        'last_name' => 'User',
                        'phone' => $phone
                    ];
                } else {
                    // Get user details
                    $user = $this->db->get_where('users', ['id' => $user_id])->row_array();

                    if (empty($user)) {
                        $this->session->set_flashdata('error', "User not found with ID $user_id.");
                        redirect('crontest');
                        return;
                    }

                    // Get detailed pending payment information for this user
                    $pending_payments = $this->User_model->get_detailed_pending_payments($user_id);

                    if (empty($pending_payments)) {
                        $this->session->set_flashdata('error', "No pending payments found for user with ID $user_id.");
                        redirect('crontest');
                        return;
                    }

                    $user_data = [
                        'id' => $user['id'],
                        'first_name' => $user['first_name'],
                        'last_name' => $user['last_name'],
                        'phone' => $phone // Use the provided phone number for testing
                    ];
                }

                // Send SMS using the same method as in Cron controller
                if ($this->send_test_payment_reminder_sms($user_data, $pending_payments)) {
                    $this->session->set_flashdata('success', "Test SMS payment reminder sent successfully to $phone");
                } else {
                    $this->session->set_flashdata('error', 'Failed to send test SMS payment reminder');
                }
            } catch (Exception $e) {
                log_message('error', 'Exception in send_test_sms_reminder: ' . $e->getMessage());
                $this->session->set_flashdata('error', 'Error: ' . $e->getMessage());
            }
        }

        redirect('crontest');
    }

    /**
     * Send test SMS payment reminder to a user (private method)
     *
     * @param array $user User data including phone number
     * @param array $pending_payments Array of pending payments
     * @return bool Success status
     */
    private function send_test_payment_reminder_sms($user, $pending_payments) {
        try {
            // Check if user has a phone number
            if (empty($user['phone'])) {
                return false;
            }

            // Load SMS library and helper
            $this->load->library('sms_lib');
            $this->load->helper('sms');

            // Calculate total pending amount
            $total_amount = 0;
            foreach ($pending_payments as $payment) {
                $total_amount += $payment['amount'];
            }

            // Get username (1st variable - user name only)
            $username = !empty($user['first_name']) ? $user['first_name'] : 'User';

            // Format amount without currency symbol (2nd variable - amount only)
            $amount_text = number_format($total_amount, 2);

            // Send pending payment SMS using DLT template (197639)
            return $this->sms_lib->send_pending_payment_notification($user['phone'], $username, $amount_text);
        } catch (Exception $e) {
            log_message('error', 'Exception in send_test_payment_reminder_sms: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Test birthday wish SMS via AJAX
     */
    public function test_birthday_wish() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');

        if (empty($phone) || empty($username)) {
            echo json_encode(['success' => false, 'error' => 'Phone and username are required']);
            return;
        }

        $result = $this->sms_lib->send_birthday_wish($phone, $username);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Birthday wish SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send birthday wish SMS']);
        }
    }

    /**
     * Test thank you shopping SMS via AJAX
     */
    public function test_thank_you_shopping() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = $this->sms_lib->send_thank_you_shopping($phone, $username, $amount);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Thank you shopping SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send thank you shopping SMS']);
        }
    }

    /**
     * Test payment failed SMS via AJAX
     */
    public function test_payment_failed() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = $this->sms_lib->send_payment_failed($phone, $username, $amount);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Payment failed SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send payment failed SMS']);
        }
    }

    /**
     * Test project payment received SMS via AJAX
     */
    public function test_project_payment_received() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = $this->sms_lib->send_project_payment_received($phone, $username, $amount);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Project payment received SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send project payment received SMS']);
        }
    }

    /**
     * Test pending payment SMS via AJAX
     */
    public function test_pending_payment() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = $this->sms_lib->send_pending_payment_notification($phone, $username, $amount);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Pending payment SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send pending payment SMS']);
        }
    }

    /**
     * Test OTP template SMS via AJAX
     */
    public function test_otp_template() {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $otp = $this->input->post('otp') ?: rand(100000, 999999);

        if (empty($phone) || empty($username)) {
            echo json_encode(['success' => false, 'error' => 'Phone and username are required']);
            return;
        }

        $result = $this->sms_lib->send_otp_template($phone, $username, $otp);

        if ($result) {
            echo json_encode(['success' => true, 'message' => "OTP template SMS sent successfully. OTP: {$otp}"]);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send OTP template SMS']);
        }
    }

    /**
     * Send test birthday email via form submission
     */
    public function send_test_birthday_email() {
        // Set form validation rules
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email');

        if ($this->form_validation->run() == FALSE) {
            $this->session->set_flashdata('error', 'Please enter a valid email address.');
        } else {
            $email = $this->input->post('email');

            try {
                // Check if email is provided
                if (empty($email)) {
                    $this->session->set_flashdata('error', 'No email address provided for test.');
                    redirect('crontest');
                    return;
                }

                // Create a test user
                $test_user = [
                    'first_name' => 'Test',
                    'last_name' => 'User',
                    'email' => $email,
                    'dob' => date('Y-m-d', strtotime('-30 years')) // 30 years ago today
                ];

                // Get user's age
                $dob = new DateTime($test_user['dob']);
                $now = new DateTime();
                $age = $now->diff($dob)->y;

                // Random selection of birthday GIFs
                $birthday_gifs = [
                    'https://media.giphy.com/media/g5R9dok94mrIvplmZd/giphy.gif', // Birthday cake
                    'https://media.giphy.com/media/26FPpSuhgHvYo9Kyk/giphy.gif', // Balloons
                    'https://media.giphy.com/media/3o6gaW2l0FJB0jt7MY/giphy.gif', // Confetti
                    'https://media.giphy.com/media/l4KibWpBGWchSqCRy/giphy.gif', // Birthday party
                    'https://media.giphy.com/media/26BRtW4zppWWjrsPu/giphy.gif'  // Happy birthday text
                ];

                // Randomly select a GIF
                $random_gif = $birthday_gifs[array_rand($birthday_gifs)];

                // Prepare data for the email template
                $data = [
                    'first_name' => $test_user['first_name'],
                    'last_name' => $test_user['last_name'],
                    'age' => $age,
                    'age_suffix' => ordinal_suffix($age),
                    'gif_url' => $random_gif
                ];

                // Prepare email subject
                $subject = "Test Birthday Email 🎂";

                // Send email using the template
                if (send_template_mail($email, $subject, 'emails/birthday_template', $data, 'Arknox Technology')) {
                    $this->session->set_flashdata('success', "Test birthday email sent successfully to $email");
                } else {
                    $this->session->set_flashdata('error', 'Failed to send test birthday email');
                }
            } catch (Exception $e) {
                log_message('error', 'Exception in send_test_birthday_email: ' . $e->getMessage());
                $this->session->set_flashdata('error', 'Error: ' . $e->getMessage());
            }
        }

        redirect('crontest');
    }

    /**
     * Filter logs by date range (AJAX)
     */
    public function filter_logs() {
        $date_from = $this->input->post('date_from');
        $date_to = $this->input->post('date_to');

        if (empty($date_from) || empty($date_to)) {
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'Date range is required']));
            return;
        }

        try {
            $logs = $this->Cron_model->get_logs_by_date_range($date_from, $date_to);

            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => true, 'logs' => $logs]));
        } catch (Exception $e) {
            log_message('error', 'Error filtering logs: ' . $e->getMessage());
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'Failed to filter logs']));
        }
    }

    /**
     * Get all logs (AJAX)
     */
    public function get_all_logs() {
        try {
            $logs = $this->Cron_model->get_all_logs();

            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => true, 'logs' => $logs]));
        } catch (Exception $e) {
            log_message('error', 'Error getting all logs: ' . $e->getMessage());
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'Failed to load logs']));
        }
    }

    /**
     * Bulk delete logs (AJAX)
     */
    public function bulk_delete_logs() {
        $log_ids = $this->input->post('log_ids');

        if (empty($log_ids) || !is_array($log_ids)) {
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'No logs selected for deletion']));
            return;
        }

        try {
            $deleted_count = $this->Cron_model->bulk_delete_logs($log_ids);

            if ($deleted_count > 0) {
                $this->output
                    ->set_content_type('application/json')
                    ->set_output(json_encode([
                        'success' => true,
                        'message' => "$deleted_count log(s) deleted successfully",
                        'deleted_count' => $deleted_count
                    ]));
            } else {
                $this->output
                    ->set_content_type('application/json')
                    ->set_output(json_encode(['success' => false, 'message' => 'No logs were deleted']));
            }
        } catch (Exception $e) {
            log_message('error', 'Error bulk deleting logs: ' . $e->getMessage());
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'Failed to delete logs']));
        }
    }

    /**
     * Delete all logs (AJAX)
     */
    public function delete_all_logs() {
        try {
            $deleted_count = $this->Cron_model->delete_all_logs();

            if ($deleted_count > 0) {
                $this->output
                    ->set_content_type('application/json')
                    ->set_output(json_encode([
                        'success' => true,
                        'message' => "All $deleted_count log(s) deleted successfully",
                        'deleted_count' => $deleted_count
                    ]));
            } else {
                $this->output
                    ->set_content_type('application/json')
                    ->set_output(json_encode(['success' => false, 'message' => 'No logs found to delete']));
            }
        } catch (Exception $e) {
            log_message('error', 'Error deleting all logs: ' . $e->getMessage());
            $this->output
                ->set_content_type('application/json')
                ->set_output(json_encode(['success' => false, 'message' => 'Failed to delete all logs']));
        }
    }

}
