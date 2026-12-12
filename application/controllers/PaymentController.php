<?php
defined('BASEPATH') or exit('No direct script access allowed');

require_once APPPATH . '/third_party/vendor/autoload.php';
use Razorpay\Api\Api;

class PaymentController extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model('PaymentModel');
        $this->load->model('Admin_model');
        $this->load->model('Settings_model');
        $this->load->model('User_model');
        $this->load->helper(['url', 'mail']);
        $this->load->library('upload');
    }

    /*------------------- offline payment-------------------- */

    /**
     * Handle Offline Payment
     */
    public function offline_payment($paymentId = null)
    {
        // Check if user is logged in
        if (!$this->session->userdata('id')) {
            $this->session->set_flashdata('error', 'Please log in to proceed with payment.');
            redirect('login');
        }

        // Get offline payment instructions
        $data['payment_instructions'] = $this->Admin_model->get_offline_payment_settings();

        if (!$paymentId) {
            $this->session->set_flashdata('error', 'Invalid payment ID.');
            redirect('payment');
        }

        $payment = $this->own_pending_period($paymentId);

        if (!$payment) {
            $this->session->set_flashdata('error', 'Payment not found.');
            redirect('payment');
        }

        // Load the manual payment view
        $data['payment'] = $payment;
        $this->load->view('users/payment/manual_payment', $data);
    }

    /**
     * Process Offline Payment Submission
     */
    public function submit()
    {
        // Set JSON response header
        header('Content-Type: application/json');
        header('Access-Control-Allow-Origin: *');

        // Get form data
        $paymentId = $this->input->post('payment_id');
        $userId = $this->input->post('user_id');
        $name = $this->input->post('name');
        $uftNumber = $this->input->post('uft_number');
        $amount = $this->input->post('amount');

        // Validate input
        if (empty($userId) || empty($name) || empty($uftNumber) || empty($amount)) {
            echo json_encode([
                'success' => false,
                'message' => 'All fields are required.'
            ]);
            return;
        }

        $payment = $this->own_pending_period($paymentId);

        if (!$payment) {
            echo json_encode([
                'success' => false,
                'message' => 'Invalid payment ID.'
            ]);
            return;
        }
        $userId = $payment['user_id'];

        // Validate amount matches payment record
        if ($amount != $payment['amount']) {
            echo json_encode([
                'success' => false,
                'message' => 'Submitted amount does not match the expected amount.'
            ]);
            return;
        }

        // Set up upload path
        $uploadPath = FCPATH . 'Uploads/screenshots/';

        // Create directory if it doesn't exist
        if (!is_dir($uploadPath)) {
            mkdir($uploadPath, 0755, true);
        }

        // Check if directory is writable
        if (!is_writable($uploadPath)) {
            echo json_encode([
                'success' => false,
                'message' => 'Upload directory is not writable. Please check server permissions.'
            ]);
            return;
        }

        // Handle file upload
        $config['upload_path'] = $uploadPath;
        $config['allowed_types'] = 'jpg|jpeg|png|gif';
        $config['max_size'] = 2048; // 2MB
        $config['file_name'] = 'screenshot_' . time() . '_' . $userId;

        $this->upload->initialize($config);

        if (!$this->upload->do_upload('screenshot')) {
            echo json_encode([
                'success' => false,
                'message' => $this->upload->display_errors('', '')
            ]);
            return;
        }

        $uploadData = $this->upload->data();
        $screenshot = $uploadData['file_name'];

        // Prepare data for saving
        $data = [
            'payment_id' => $paymentId,
            'user_id' => $userId,
            'name' => $name,
            'uft_number' => $uftNumber,
            'amount' => $amount,
            'screenshot' => $screenshot,
            'created_at' => date('Y-m-d H:i:s'),
            'status' => 'pending'
        ];

        // Save to database
        if ($this->PaymentModel->saveOfflinePayment($data)) {
            echo json_encode([
                'success' => true,
                'message' => 'Payment details submitted successfully. Awaiting verification.'
            ]);
        } else {
            echo json_encode([
                'success' => false,
                'message' => 'Failed to submit payment details.'
            ]);
        }
    }

    /* -------------- online payment razorpay ----------------------*/
    public function online_payment($paymentId = null)
    {
        // Check if user is logged in
        if (!($this->session->userdata('user_id') ?: $this->session->userdata('id'))) {
            $this->session->set_flashdata('error', 'Please log in to proceed with payment.');
            redirect('login');
        }

        if (!$paymentId) {
            $this->session->set_flashdata('error', 'Invalid payment ID.');
            redirect('payment');
        }

        $payment = $this->own_pending_period($paymentId);

        if (!$payment) {
            $this->session->set_flashdata('error', 'Payment not found.');
            redirect('payment');
        }

        // Load the manual payment view
        $data['payment'] = $payment;
        $this->load->view('users/payment/online_payment', $data);
    }

    /**
     * Process Online Payment s
     */

    /**
     * Create Razorpay Order with enhanced security and automatic 18% tax calculation
     */
    public function create_order()
    {
        // Set JSON response header
        $this->output->set_content_type('application/json');

        $payment = $this->own_pending_period($this->input->post('payment_id'));
        if (!$payment) {
            $this->output->set_output(json_encode(['error' => 'This payment is not available']));
            return;
        }

        $base_amount = (float) $payment['amount'];
        $paymentId = $payment['id'];
        $userId = $payment['user_id'];

        // Validate base amount
        if ($base_amount <= 0) {
            $this->output->set_output(json_encode(['error' => 'Invalid amount']));
            return;
        }

        // Validate user ID
        if (!$userId) {
            $this->output->set_output(json_encode(['error' => 'Invalid user ID']));
            return;
        }

        // Calculate total amount with 18% GST automatically
        $tax_rate = $this->PaymentModel->get_tax_rate_for_payment($paymentId);
        $tax_amount = round($base_amount * ($tax_rate / 100), 2);
        $total_amount = $base_amount + $tax_amount;

        // Prepare order data with tax calculation
        $orderData = [
            'base_amount' => $base_amount,
            'tax_rate' => $tax_rate,
            'tax_amount' => $tax_amount,
            'amount' => $total_amount, // Total amount including 18% tax
            'user_id' => $userId,
            'payment_id' => $paymentId
        ];

        // Load JWT and HMAC helpers
        $this->load->helper('jwt_helper');
        $this->load->helper('hmac_helper');

        // Create order with enhanced security
        $order = $this->PaymentModel->createRazorpayOrder($orderData);

        if ($order) {
            // Fetch user details from database instead of session
            $this->load->model('User_model');
            $user = $this->User_model->get_user_by_id_full($userId);

            // Prepare user data with fallback values
            $user_name = '';
            $user_email = '';
            $user_phone = '';

            if ($user) {
                $user_name = trim(($user['first_name'] ?? '') . ' ' . ($user['last_name'] ?? ''));
                $user_email = $user['email'] ?? '';
                $user_phone = $user['phone'] ?? '';
            }

            // Return order details with security token
            // Get active Razorpay key based on environment
            $active_keys = $this->Settings_model->get_active_razorpay_keys();
            $razorpay_key = $active_keys['key_id'];

            // If key is empty, try to get from config as fallback
            if (empty($razorpay_key)) {
                $this->load->config('config');
                $razorpay_key = $this->config->item('razorpay_key_id') ?: '';

                // Log warning if key is still empty
                if (empty($razorpay_key)) {
                    log_message('warning', 'Razorpay API key not found in database or config');
                }
            }

            $this->output->set_output(json_encode([
                'order_id' => $order['id'],
                'amount' => $order['amount'], // Total amount including 18% GST (in paise)
                'base_amount' => $base_amount, // Base amount without tax
                'tax_rate' => $tax_rate, // 18% GST
                'tax_amount' => $tax_amount, // Tax amount
                'total_amount' => $total_amount, // Total amount including tax
                'key' => $razorpay_key,
                'security_token' => $order['security_token'],
                'name' => $user_name,
                'email' => $user_email,
                'phone_number' => $user_phone,
                'currency' => 'INR',
                'description' => 'Payment including 18% GST'
            ]));
        } else {
            $this->output->set_output(json_encode(['error' => 'Failed to create order']));
        }
    }

    /**
     * Verify Razorpay Payment with enhanced security
     */
    public function verify_payment()
    {
        // Set JSON response header
        $this->output->set_content_type('application/json');

        // Get JSON input
        $input = json_decode(file_get_contents('php://input'), true);

        // Validate required parameters
        if (!isset($input['razorpay_payment_id']) || !isset($input['razorpay_order_id']) ||
            !isset($input['razorpay_signature']) || !isset($input['payment_id']) ||
            !isset($input['user_id'])) {
            $this->output->set_output(json_encode(['error' => 'Missing required parameters']));
            return;
        }

        // Load JWT and HMAC helpers
        $this->load->helper('jwt_helper');
        $this->load->helper('hmac_helper');

        // Check for security token
        if (isset($input['security_token'])) {
            // Add security token to verification data
            $input['security_token'] = $input['security_token'];
        }

        // Verify payment with enhanced security
        $result = $this->PaymentModel->verifyRazorpayPayment($input);

        if ($result && isset($result['success']) && $result['success']) {
            // Send payment confirmation email
            $email_sent = $this->send_payment_confirmation_email(
                $input['user_id'],
                $input['payment_id'],
                $input['razorpay_payment_id'],
                $input['razorpay_order_id'],
                'razorpay'
            );

            // Send project payment received SMS using DLT template (197638)
            $sms_sent = $this->send_project_payment_confirmation_sms(
                $input['user_id'],
                $input['payment_id']
            );

            // Log email sending status
            if (!$email_sent) {
                log_message('warning', 'Payment confirmation email could not be sent. Payment ID: ' . $input['payment_id']);
                // Continue with success response even if email fails
            }

            // Log SMS sending status
            if (!$sms_sent) {
                log_message('warning', 'Project payment confirmation SMS could not be sent. Payment ID: ' . $input['payment_id']);
                // Continue with success response even if SMS fails
            }

            // Return success with response token for additional verification
            $this->output->set_output(json_encode([
                'success' => true,
                'response_token' => $result['response_token'],
                'email_sent' => $email_sent
            ]));
        } else {
            // Send payment failed SMS using DLT template (197637)
            $this->send_project_payment_failed_sms($input['user_id'], $input['payment_id']);

            $this->output->set_output(json_encode(['error' => 'Payment verification failed']));
        }
    }

    /** The signed-in user's own unpaid payment period. Amount and owner always come from here, never from the browser. */
    private function own_pending_period($paymentId)
    {
        $userId = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $payment = $userId && $paymentId ? $this->PaymentModel->getPaymentById((int) $paymentId) : null;

        return ($payment && (int) $payment['user_id'] === (int) $userId && $payment['payment_status'] === 'pending') ? $payment : null;
    }

    /**
     * Send payment confirmation email to user
     *
     * @param int $user_id User ID
     * @param int $payment_id Payment ID
     * @param string $transaction_id Transaction ID
     * @param string $order_id Order ID
     * @param string $gateway Payment gateway (razorpay or cashfree)
     * @return bool Success status
     */
    private function send_payment_confirmation_email($user_id, $payment_id, $transaction_id, $order_id, $gateway = 'razorpay')
    {
        try {
            // Load PDF helper
            $this->load->helper('pdf');

            // Get user details
            $user = $this->User_model->getUserById($user_id);
            if (!$user) {
                log_message('error', 'User not found for payment confirmation email. User ID: ' . $user_id);
                return false;
            }

            // Get payment details
            $payment = $this->PaymentModel->getPaymentById($payment_id);
            if (!$payment) {
                log_message('error', 'Payment not found for confirmation email. Payment ID: ' . $payment_id);
                return false;
            }

            // Get user email from session or database
            $user_email = $this->session->userdata('email');
            if (empty($user_email)) {
                $user_details = $this->User_model->getUserById($user_id);
                $user_email = $user_details['email'] ?? '';

                if (empty($user_email)) {
                    log_message('error', 'User email not found for payment confirmation. User ID: ' . $user_id);
                    return false;
                }
            }

            // Get GST breakdown from online_payments table
            $this->db->where('payment_id', $payment_id);
            $this->db->where('transaction_id', $transaction_id);
            $this->db->order_by('id', 'DESC');
            $this->db->limit(1);
            $online_payment = $this->db->get('online_payments')->row_array();

            $gst_breakdown = null;
            if ($online_payment && !empty($online_payment['payment_details'])) {
                $payment_details = json_decode($online_payment['payment_details'], true);
                if (isset($payment_details['gst_breakdown'])) {
                    $gst_breakdown = $payment_details['gst_breakdown'];
                }
            }

            // Use the GST breakdown from database
            $total_amount = $payment['amount']; // Total amount including GST

            if ($gst_breakdown) {
                // Use stored GST breakdown
                $base_amount = $gst_breakdown['base_amount'];
                $gst_amount = $gst_breakdown['tax_amount'];
                $gst_rate = $gst_breakdown['tax_rate'] ?? 18;
            } else {
                // Calculate if not stored (backward compatibility)
                $base_amount = $total_amount / 1.18;
                $gst_amount = $total_amount - $base_amount;
                $gst_rate = 18;
            }

            // Determine payment method display name
            $payment_method_name = ($gateway === 'cashfree') ? 'Cashfree' : 'Razorpay';

            // Prepare data for the email template
            $data = [
                'user_name'      => $user['first_name'] ?? 'Customer',
                'transaction_id' => $transaction_id,
                'amount'         => number_format($total_amount, 2), // Total amount including GST
                'base_amount'    => number_format($base_amount, 2),
                'gst_amount'     => number_format($gst_amount, 2),
                'gst_rate'       => number_format($gst_rate, 0),
                'currency'       => 'INR',
                'payment_date'   => date('F j, Y, g:i a'),
                'payment_method' => $payment_method_name,
                'dashboard_url'  => base_url('users/dashboard')
            ];

            // Generate PDF invoice for project payment
            $pdf_path = null;
            $attachments = [];

            try {
                $pdf_path = $this->generate_project_payment_invoice_pdf($user, $payment, $transaction_id, $order_id);
                if ($pdf_path && file_exists($pdf_path)) {
                    $attachments[] = $pdf_path;
                    log_message('info', 'PDF invoice generated and will be attached: ' . $pdf_path);
                } else {
                    log_message('warning', 'Failed to generate PDF invoice for payment: ' . $payment_id);
                }
            } catch (Exception $pdf_e) {
                log_message('error', 'Exception while generating PDF invoice: ' . $pdf_e->getMessage());
            }

            // Send email with PDF attachment using user-friendly error handling
            $result = send_template_mail_with_user_feedback(
                $user_email,
                'Payment Confirmation - Transaction #' . $transaction_id,
                'emails/payment_confirmation',
                $data,
                'ArKnox',
                $attachments  // Pass attachments array
            );

            // Clean up temporary PDF file
            if ($pdf_path) {
                cleanup_temp_pdf($pdf_path);
            }

            if (!$result['success']) {
                log_message('error', 'Failed to send payment confirmation email: ' . $result['message']);
            }

            return $result['success'];

        } catch (Exception $e) {
            log_message('error', 'Exception in send_payment_confirmation_email: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Generate PDF invoice for project payments
     */
    private function generate_project_payment_invoice_pdf($user, $payment, $transaction_id, $order_id)
    {
        try {
            // Load required libraries
            $this->load->library('parser');

            $tax_rate = $this->PaymentModel->get_tax_rate_for_payment($payment['id']);
            $title = !empty($payment['billing_month']) ? $payment['label'] : 'Project Payment';

            return generate_project_invoice_pdf(project_payment_invoice_data($user, $payment, $tax_rate, $transaction_id, $title));

        } catch (Exception $e) {
            log_message('error', 'Exception in generate_project_payment_invoice_pdf: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Send project payment confirmation SMS using DLT template (197638)
     */
    private function send_project_payment_confirmation_sms($user_id, $payment_id)
    {
        try {
            // Load models
            $this->load->model('User_model');
            $this->load->model('PaymentModel');

            // Get user and payment details
            $user = $this->User_model->getUserById($user_id);
            $payment = $this->PaymentModel->getPaymentById($payment_id);

            if (!$user || !$payment) {
                log_message('error', 'User or payment not found for SMS. User ID: ' . $user_id . ', Payment ID: ' . $payment_id);
                return false;
            }

            // Check if user has phone number
            if (empty($user['phone'])) {
                log_message('info', 'No phone number available for project payment SMS. User ID: ' . $user_id);
                return false;
            }

            // Load SMS library and helper
            $this->load->library('sms_lib');
            $this->load->helper('sms');

            // Get user's name
            $username = !empty($user['first_name']) ? $user['first_name'] : 'Customer';

            // Format amount - total amount including GST (18%) without rupee symbol
            $total_amount = $payment['amount']; // This is the total amount including GST
            $amount = number_format($total_amount, 2);

            // Send project payment received SMS using DLT template (197638)
            $result = $this->sms_lib->send_project_payment_received($user['phone'], $username, $amount);

            if ($result) {
                log_message('info', "Project payment confirmation SMS sent to {$user['phone']} for payment ID {$payment_id}");
                return true;
            } else {
                log_message('error', "Failed to send project payment confirmation SMS to {$user['phone']} for payment ID {$payment_id}");
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_project_payment_confirmation_sms: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Send project payment failed SMS using DLT template (197637)
     */
    private function send_project_payment_failed_sms($user_id, $payment_id)
    {
        try {
            // Load models
            $this->load->model('User_model');
            $this->load->model('PaymentModel');

            // Get user and payment details
            $user = $this->User_model->getUserById($user_id);
            $payment = $this->PaymentModel->getPaymentById($payment_id);

            if (!$user || !$payment) {
                log_message('error', 'User or payment not found for failed SMS. User ID: ' . $user_id . ', Payment ID: ' . $payment_id);
                return false;
            }

            // Check if user has phone number
            if (empty($user['phone'])) {
                log_message('info', 'No phone number available for payment failed SMS. User ID: ' . $user_id);
                return false;
            }

            // Load SMS library and helper
            $this->load->library('sms_lib');
            $this->load->helper('sms');

            // Get user's name
            $username = !empty($user['first_name']) ? $user['first_name'] : 'Customer';

            // Format amount - total amount including GST (18%) without rupee symbol
            $total_amount = $payment['amount']; // This is the total amount including GST
            $amount = number_format($total_amount, 2);

            // Send payment failed SMS using DLT template (197637)
            $result = $this->sms_lib->send_payment_failed($user['phone'], $username, $amount);

            if ($result) {
                log_message('info', "Project payment failed SMS sent to {$user['phone']} for payment ID {$payment_id}");
                return true;
            } else {
                log_message('error', "Failed to send project payment failed SMS to {$user['phone']} for payment ID {$payment_id}");
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_project_payment_failed_sms: ' . $e->getMessage());
            return false;
        }
    }

    /* -------------- Cashfree Payment Gateway ----------------------*/

    /**
     * Create Cashfree Order with 18% tax calculation
     */
    public function create_cashfree_order()
    {
        // Start output buffering to prevent any accidental output
        ob_start();

        try {
            // Clear any previous output
            if (ob_get_length()) ob_clean();

            // Set JSON response header
            header('Content-Type: application/json');
            $this->output->set_content_type('application/json');

            // Check if user is logged in
            if (!$this->session->userdata('id')) {
                echo json_encode(['error' => 'User not logged in']);
                ob_end_flush();
                return;
            }

            $payment = $this->own_pending_period($this->input->post('payment_id'));
            if (!$payment) {
                echo json_encode(['error' => 'This payment is not available']);
                ob_end_flush();
                return;
            }

            $base_amount = (float) $payment['amount'];
            $paymentId = $payment['id'];
            $userId = $payment['user_id'];

            // Validate base amount
            if ($base_amount <= 0) {
                echo json_encode(['error' => 'Invalid amount']);
                ob_end_flush();
                return;
            }

            // Calculate total amount with 18% GST
            $tax_rate = $this->PaymentModel->get_tax_rate_for_payment($paymentId);
            $tax_amount = round($base_amount * ($tax_rate / 100), 2);
            $total_amount = $base_amount + $tax_amount;

            // Get active Cashfree keys
            $active_keys = $this->Settings_model->get_active_cashfree_keys();

            if (!$active_keys['is_active'] || empty($active_keys['app_id']) || empty($active_keys['secret_key'])) {
                echo json_encode(['error' => 'Cashfree payment gateway is not configured']);
                ob_end_flush();
                return;
            }

            // Determine API URL based on environment
            $api_url = $active_keys['environment'] === 'live'
                ? 'https://api.cashfree.com/pg/orders'
                : 'https://sandbox.cashfree.com/pg/orders';

            // Generate unique order ID
            $order_id = 'CF_ORDER_' . $paymentId . '_' . time();

            // Fetch user details from database instead of session
            $this->load->model('User_model');
            $user = $this->User_model->get_user_by_id_full($userId);

            // Prepare user data with fallback values
            $user_name = 'Guest User';
            $user_email = '';
            $user_phone = '0000000000'; // Default phone for Cashfree (required field)

            if ($user) {
                $user_name = trim(($user['first_name'] ?? '') . ' ' . ($user['last_name'] ?? ''));
                if (empty($user_name)) {
                    $user_name = 'Guest User';
                }
                $user_email = $user['email'] ?? '';

                // Cashfree requires phone number, use default if not available
                if (!empty($user['phone'])) {
                    $user_phone = $user['phone'];
                } else {
                    log_message('warning', 'User ' . $userId . ' has no phone number, using default for Cashfree');
                }
            }

            // Prepare Cashfree order data
            $order_data = [
                'order_id' => $order_id,
                'order_amount' => $total_amount,
                'order_currency' => 'INR',
                'customer_details' => [
                    'customer_id' => 'USER_' . $userId,
                    'customer_name' => $user_name,
                    'customer_email' => $user_email,
                    'customer_phone' => $user_phone
                ],
                'order_meta' => [
                    'return_url' => base_url('payment/cashfree_callback'),
                    'notify_url' => base_url('payment/cashfree_webhook')
                ],
                'order_note' => 'Payment including 18% GST'
            ];

            // Create Cashfree order via API
            $json_payload = json_encode($order_data);

            $ch = curl_init($api_url);
            curl_setopt($ch, CURLOPT_POST, 1);
            curl_setopt($ch, CURLOPT_POSTFIELDS, $json_payload);
            curl_setopt($ch, CURLOPT_RETURNTRANSFER, true);
            curl_setopt($ch, CURLOPT_HTTPHEADER, [
                'Content-Type: application/json',
                'x-api-version: 2023-08-01',
                'x-client-id: ' . $active_keys['app_id'],
                'x-client-secret: ' . $active_keys['secret_key']
            ]);

            $response = curl_exec($ch);
            $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
            $curl_error = curl_error($ch);
            curl_close($ch);

            if ($curl_error) {
                log_message('error', 'Cashfree cURL Error: ' . $curl_error);
                echo json_encode(['error' => 'Connection error: ' . $curl_error]);
                ob_end_flush();
                return;
            }

            if ($http_code === 200) {
                $result = json_decode($response, true);

                if (!$result) {
                    log_message('error', 'Cashfree: Failed to decode JSON response - ' . $response);
                    echo json_encode(['error' => 'Invalid response from Cashfree']);
                    ob_end_flush();
                    return;
                }

                // Check if response has required fields
                if (!isset($result['payment_session_id'])) {
                    log_message('error', 'Cashfree: payment_session_id not found in response - ' . json_encode($result));
                    echo json_encode([
                        'error' => 'Invalid response from Cashfree: ' . ($result['message'] ?? 'Unknown error')
                    ]);
                    ob_end_flush();
                    return;
                }

                // Store order details in database for verification
                $store_result = $this->PaymentModel->storeCashfreeOrder([
                    'order_id' => $order_id,
                    'payment_id' => $paymentId,
                    'user_id' => $userId,
                    'base_amount' => $base_amount,
                    'tax_amount' => $tax_amount,
                    'total_amount' => $total_amount,
                    'cashfree_order_id' => $result['cf_order_id'] ?? $order_id,
                    'payment_session_id' => $result['payment_session_id'] ?? '',
                    'created_at' => date('Y-m-d H:i:s')
                ]);

                if (!$store_result) {
                    log_message('error', 'Cashfree: Failed to store order in database');
                }

                echo json_encode([
                    'success' => true,
                    'order_id' => $order_id,
                    'payment_session_id' => $result['payment_session_id'],
                    'order_token' => $result['order_token'] ?? '',
                    'base_amount' => $base_amount,
                    'tax_rate' => $tax_rate,
                    'tax_amount' => $tax_amount,
                    'total_amount' => $total_amount
                ]);
                ob_end_flush();
            } else {
                $error_response = json_decode($response, true);
                $error_message = $error_response['message'] ?? 'Unknown error';

                log_message('error', 'Cashfree order creation failed - HTTP ' . $http_code . ': ' . $response);

                echo json_encode([
                    'error' => 'Failed to create Cashfree order: ' . $error_message,
                    'http_code' => $http_code
                ]);
                ob_end_flush();
            }

        } catch (Exception $e) {
            log_message('error', 'Cashfree create_order Exception: ' . $e->getMessage());
            echo json_encode(['error' => 'Server error: ' . $e->getMessage()]);
            ob_end_flush();
        }
    }

    /**
     * Cashfree Payment Callback
     */
    public function cashfree_callback()
    {
        $order_id = $this->input->get('order_id');

        if (!$order_id) {
            $this->session->set_flashdata('error', 'Invalid order ID');
            redirect('users/pending_payment');
            return;
        }

        // Get active Cashfree keys
        $active_keys = $this->Settings_model->get_active_cashfree_keys();

        // Determine API URL based on environment
        $api_url = $active_keys['environment'] === 'live'
            ? 'https://api.cashfree.com/pg/orders/' . $order_id
            : 'https://sandbox.cashfree.com/pg/orders/' . $order_id;

        // Verify order status with Cashfree API
        $ch = curl_init($api_url);
        curl_setopt($ch, CURLOPT_RETURNTRANSFER, true);
        curl_setopt($ch, CURLOPT_HTTPHEADER, [
            'x-api-version: 2023-08-01',
            'x-client-id: ' . $active_keys['app_id'],
            'x-client-secret: ' . $active_keys['secret_key']
        ]);

        $response = curl_exec($ch);
        $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        curl_close($ch);

        if ($http_code === 200) {
            $order_data = json_decode($response, true);

            if ($order_data['order_status'] === 'PAID') {
                // Get stored order details
                $stored_order = $this->PaymentModel->getCashfreeOrderByOrderId($order_id);

                if ($stored_order) {
                    // Update payment status
                    $update_result = $this->PaymentModel->updatePaymentStatus(
                        $stored_order['payment_id'],
                        'paid',
                        $order_data['cf_order_id'],
                        'cashfree'
                    );

                    if ($update_result) {
                        // Send confirmation email and SMS
                        $this->send_payment_confirmation_email(
                            $stored_order['user_id'],
                            $stored_order['payment_id'],
                            $order_data['cf_order_id'],
                            $order_id,
                            'cashfree'
                        );

                        $this->send_project_payment_confirmation_sms(
                            $stored_order['user_id'],
                            $stored_order['payment_id']
                        );

                        // Redirect to success page with payment details
                        $data = [
                            'payment_success' => '1',
                            'payment_id' => $order_data['cf_order_id'],
                            'order_id' => $order_id,
                            'total_amount' => number_format($stored_order['total_amount'], 2),
                            'base_amount' => number_format($stored_order['base_amount'], 2),
                            'tax_amount' => number_format($stored_order['tax_amount'], 2),
                            'gateway' => 'cashfree'
                        ];
                        $query_string = http_build_query($data);
                        redirect('users/cashfree_success?' . $query_string);
                        return;
                    }
                }
            } else {
                $this->session->set_flashdata('error', 'Payment was not successful');
            }
        } else {
            $this->session->set_flashdata('error', 'Failed to verify payment');
        }

        redirect('users/pending_payment');
    }

    /**
     * Cashfree Webhook Handler
     * This endpoint receives asynchronous payment notifications from Cashfree
     */
    public function cashfree_webhook()
    {
        // Set JSON response header
        $this->output->set_content_type('application/json');

        try {
            // Get raw POST data
            $raw_data = file_get_contents('php://input');

            // Log webhook received
            log_message('info', 'Cashfree Webhook Received: ' . $raw_data);

            // Get webhook signature from headers
            $signature = $this->input->get_request_header('x-webhook-signature', true);
            $timestamp = $this->input->get_request_header('x-webhook-timestamp', true);

            // Get Cashfree settings for webhook secret
            $cashfree_settings = $this->Settings_model->get_cashfree_settings();
            $webhook_secret = $cashfree_settings['webhook_secret'] ?? '';

            // Verify webhook signature
            if (!empty($webhook_secret)) {
                $expected_signature = $this->generate_cashfree_signature($raw_data, $timestamp, $webhook_secret);

                if ($signature !== $expected_signature) {
                    log_message('error', 'Cashfree Webhook: Invalid signature');
                    $this->output->set_output(json_encode([
                        'status' => 'error',
                        'message' => 'Invalid signature'
                    ]));
                    return;
                }
            }

            // Parse webhook data
            $webhook_data = json_decode($raw_data, true);

            if (!$webhook_data || !isset($webhook_data['type'])) {
                log_message('error', 'Cashfree Webhook: Invalid data format');
                $this->output->set_output(json_encode([
                    'status' => 'error',
                    'message' => 'Invalid data format'
                ]));
                return;
            }

            // Handle different webhook events
            $event_type = $webhook_data['type'];

            switch ($event_type) {
                case 'PAYMENT_SUCCESS_WEBHOOK':
                    $this->handle_cashfree_payment_success($webhook_data['data']);
                    break;

                case 'PAYMENT_FAILED_WEBHOOK':
                    $this->handle_cashfree_payment_failed($webhook_data['data']);
                    break;

                case 'PAYMENT_USER_DROPPED_WEBHOOK':
                    log_message('info', 'Cashfree Webhook: User dropped payment - Order ID: ' . ($webhook_data['data']['order']['order_id'] ?? 'unknown'));
                    break;

                default:
                    log_message('info', 'Cashfree Webhook: Unhandled event type - ' . $event_type);
                    break;
            }

            // Send success response to Cashfree
            $this->output->set_output(json_encode([
                'status' => 'success',
                'message' => 'Webhook processed'
            ]));

        } catch (Exception $e) {
            log_message('error', 'Cashfree Webhook Exception: ' . $e->getMessage());
            $this->output->set_output(json_encode([
                'status' => 'error',
                'message' => 'Internal server error'
            ]));
        }
    }

    /**
     * Generate Cashfree webhook signature for verification
     */
    private function generate_cashfree_signature($raw_data, $timestamp, $secret)
    {
        $signature_data = $timestamp . $raw_data;
        return base64_encode(hash_hmac('sha256', $signature_data, $secret, true));
    }

    /**
     * Handle successful Cashfree payment webhook
     */
    private function handle_cashfree_payment_success($payment_data)
    {
        try {
            // Extract order information
            $order_id = $payment_data['order']['order_id'] ?? '';
            $cf_payment_id = $payment_data['payment']['cf_payment_id'] ?? '';
            $order_amount = $payment_data['order']['order_amount'] ?? 0;

            log_message('info', 'Cashfree Payment Success Webhook - Order ID: ' . $order_id . ', Payment ID: ' . $cf_payment_id);

            // Get stored order details
            $stored_order = $this->PaymentModel->getCashfreeOrderByOrderId($order_id);

            if (!$stored_order) {
                log_message('error', 'Cashfree Webhook: Order not found in database - ' . $order_id);
                return false;
            }

            // Check if payment is already processed
            $payment_status = $this->PaymentModel->getPaymentById($stored_order['payment_id']);
            if ($payment_status && $payment_status['payment_status'] === 'paid') {
                log_message('info', 'Cashfree Webhook: Payment already processed - ' . $order_id);
                return true;
            }

            // Update payment status
            $update_result = $this->PaymentModel->updatePaymentStatus(
                $stored_order['payment_id'],
                'paid',
                $cf_payment_id,
                'cashfree'
            );

            if ($update_result) {
                log_message('info', 'Cashfree Webhook: Payment status updated successfully - Payment ID: ' . $stored_order['payment_id']);

                // Send confirmation email and SMS
                $this->send_payment_confirmation_email(
                    $stored_order['user_id'],
                    $stored_order['payment_id'],
                    $cf_payment_id,
                    $order_id,
                    'cashfree'
                );

                $this->send_project_payment_confirmation_sms(
                    $stored_order['user_id'],
                    $stored_order['payment_id']
                );

                return true;
            } else {
                log_message('error', 'Cashfree Webhook: Failed to update payment status - Payment ID: ' . $stored_order['payment_id']);
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Cashfree Payment Success Handler Exception: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * DB Monitor Cashfree webhook — handles ArknoxMonitor invoice mark-paid.
     * Called server-to-server by Cashfree; no user session required.
     */
    public function db_monitor_cashfree_webhook()
    {
        $this->output->set_content_type('application/json');
        $raw  = file_get_contents('php://input');

        $this->load->model('Settings_model');
        $secret_for_sig = ($this->Settings_model->get_cashfree_settings()['webhook_secret'] ?? '')
            ?: ($this->Settings_model->get_active_cashfree_keys()['secret_key'] ?? '');
        $expected = base64_encode(hash_hmac('sha256', $this->input->get_request_header('x-webhook-timestamp', true) . $raw, $secret_for_sig, true));
        if ($secret_for_sig === '' || !hash_equals($expected, (string) $this->input->get_request_header('x-webhook-signature', true))) {
            $this->output->set_status_header(401);
            $this->output->set_output(json_encode(['status' => 'error', 'message' => 'Invalid signature']));
            return;
        }

        $data = json_decode($raw, true);

        if (!$data || ($data['type'] ?? '') !== 'PAYMENT_SUCCESS_WEBHOOK') {
            $this->output->set_output(json_encode(['status' => 'ok']));
            return;
        }

        $order_id = $data['data']['order']['order_id'] ?? '';
        if (preg_match('/^DBMON_(\d+)_(\d{4})_(\d{1,2})_/', $order_id, $m)) {
            $uid         = (int)$m[1];
            $year        = (int)$m[2];
            $month       = (int)$m[3];
            $monitor_url = $this->User_model->get_monitor_api_url($uid);
            $secret      = $this->User_model->get_monitor_api_secret($uid);
            if ($monitor_url) {
                $mark_url = rtrim($monitor_url, '/') . '/invoice/mark-paid';
                $headers  = ['Content-Type: application/json', 'Accept: application/json'];
                if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;
                $ch = curl_init($mark_url);
                curl_setopt_array($ch, [
                    CURLOPT_POST           => 1,
                    CURLOPT_POSTFIELDS     => json_encode(['year' => $year, 'month' => $month]),
                    CURLOPT_RETURNTRANSFER => true,
                    CURLOPT_TIMEOUT        => 10,
                    CURLOPT_HTTPHEADER     => $headers,
                ]);
                curl_exec($ch);
                curl_close($ch);
            }
        }

        $this->output->set_output(json_encode(['status' => 'ok']));
    }

    /**
     * Handle failed Cashfree payment webhook
     */
    private function handle_cashfree_payment_failed($payment_data)
    {
        try {
            // Extract order information
            $order_id = $payment_data['order']['order_id'] ?? '';
            $error_message = $payment_data['payment']['payment_message'] ?? 'Payment failed';

            log_message('info', 'Cashfree Payment Failed Webhook - Order ID: ' . $order_id . ', Message: ' . $error_message);

            // Get stored order details
            $stored_order = $this->PaymentModel->getCashfreeOrderByOrderId($order_id);

            if (!$stored_order) {
                log_message('error', 'Cashfree Webhook: Order not found in database - ' . $order_id);
                return false;
            }

            // Send payment failed SMS
            $this->send_project_payment_failed_sms(
                $stored_order['user_id'],
                $stored_order['payment_id']
            );

            return true;

        } catch (Exception $e) {
            log_message('error', 'Cashfree Payment Failed Handler Exception: ' . $e->getMessage());
            return false;
        }
    }
}

