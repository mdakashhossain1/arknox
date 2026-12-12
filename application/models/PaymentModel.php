<?php
defined('BASEPATH') or exit('No direct script access allowed');

class PaymentModel extends CI_Model
{
    private $razorpay_key;
    private $razorpay_secret;

    public function __construct()
    {
        parent::__construct();
        $this->load->helper('jwt_helper');
        $this->load->helper('hmac_helper');
        $this->load->model('Settings_model');

        // Get active Razorpay keys based on environment (localhost = test, production = live)
        $active_keys = $this->Settings_model->get_active_razorpay_keys();

        // Use the environment-appropriate keys
        if (!empty($active_keys['key_id']) && !empty($active_keys['key_secret'])) {
            $this->razorpay_key = $active_keys['key_id'];
            $this->razorpay_secret = $active_keys['key_secret'];

            // Log which environment keys are being used
            log_message('info', 'Razorpay: Using ' . $active_keys['environment'] . ' keys');
        } else {
            // Fallback to config if available
            $this->load->config('config');
            $this->razorpay_key = $this->config->item('razorpay_key_id') ?: '';
            $this->razorpay_secret = $this->config->item('razorpay_key_secret') ?: '';

            // Log warning if keys are still empty
            if (empty($this->razorpay_key) || empty($this->razorpay_secret)) {
                log_message('warning', 'Razorpay API keys not found in database or config');
            } else {
                log_message('info', 'Razorpay: Using fallback config keys');
            }
        }
    }

    /**
     * Get Payment Details by ID
     * @param int $paymentId
     * @return array|null
     */
    public function getPaymentById($paymentId)
    {
        $this->db->where('id', $paymentId);
        $query = $this->db->get('payment_periods');
        return $query->row_array();
    }

    /**
     * Check if Razorpay API keys are configured
     * @return bool True if keys are configured, false otherwise
     */
    private function areRazorpayKeysConfigured()
    {
        if (empty($this->razorpay_key) || empty($this->razorpay_secret)) {
            log_message('error', 'Razorpay API keys are not configured');
            return false;
        }
        return true;
    }

    /**
     * Get security key by name
     * @param string $keyName
     * @return string|null
     */
    private function getSecurityKey($keyName)
    {
        $this->db->where('key_name', $keyName);
        $this->db->where('is_active', 1);
        $query = $this->db->get('payment_security_keys');
        $result = $query->row_array();

        return $result ? $result['key_value'] : null;
    }

    public function saveOfflinePayment($data)
    {
        try {
            $result = $this->db->insert('offline_payments', $data);

            if (!$result) {
                $error = $this->db->error();
                log_message('error', 'Database error: ' . json_encode($error));
                return false;
            }

            return $this->db->insert_id();
        } catch (Exception $e) {
            log_message('error', 'Exception in saveOfflinePayment: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Create Razorpay Order with enhanced security
     * @param array $data Order data
     * @return array|bool Order details or false on failure
     */
    public function createRazorpayOrder($data)
    {
        try {
            // Check if Razorpay keys are configured
            if (!$this->areRazorpayKeysConfigured()) {
                return false;
            }

            require_once APPPATH . '/third_party/vendor/autoload.php';
            $api = new \Razorpay\Api\Api($this->razorpay_key, $this->razorpay_secret);

            // Generate nonce
            $nonce = generate_nonce();

            // Get JWT secret key
            $jwtSecret = $this->getSecurityKey('jwt_secret');
            if (!$jwtSecret) {
                log_message('error', 'JWT secret key not found');
                return false;
            }

            // Get HMAC secret key
            $hmacSecret = $this->getSecurityKey('hmac_secret');
            if (!$hmacSecret) {
                log_message('error', 'HMAC secret key not found');
                return false;
            }

            // Prepare order data
            // Validate and convert amount to integer paise
            $amount = (float) $data['amount'];
            if ($amount <= 0) {
                log_message('error', 'Invalid amount for Razorpay order: ' . $data['amount']);
                return false;
            }

            // Ensure amount is properly converted to integer paise
            $amount_in_paise = (int) round($amount * 100);

            // Additional validation - Razorpay minimum amount is 1 paise
            if ($amount_in_paise < 1) {
                log_message('error', 'Amount too small for Razorpay order: ' . $data['amount'] . ' (converted to ' . $amount_in_paise . ' paise)');
                return false;
            }

            $orderData = [
                'amount' => $amount_in_paise, // Convert to paise as integer
                'currency' => 'INR',
                'receipt' => 'order_rcptid_' . uniqid(),
                'payment_capture' => 1, // Auto-capture payment
                'notes' => [
                    'nonce' => $nonce
                ]
            ];

            // Create JWT token with order data
            $tokenPayload = [
                'amount' => $orderData['amount'],
                'currency' => $orderData['currency'],
                'receipt' => $orderData['receipt'],
                'nonce' => $nonce,
                'user_id' => $data['user_id'] ?? null
            ];

            $requestToken = generate_jwt($tokenPayload, $jwtSecret, 3600); // 1 hour expiry

            // Generate HMAC for the request
            $requestHmac = generate_hmac($tokenPayload, $hmacSecret);

            // Create Razorpay order
            $order = $api->order->create($orderData);

            if ($order) {
                // Store order details with security tokens and GST breakdown
                $this->storeOrderSecurityDetails([
                    'order_id' => $order['id'],
                    'user_id' => $data['user_id'] ?? null,
                    'amount' => $data['amount'],
                    'base_amount' => $data['base_amount'] ?? null,
                    'tax_amount' => $data['tax_amount'] ?? null,
                    'tax_rate' => $data['tax_rate'] ?? null,
                    'payment_id' => $data['payment_id'] ?? null,
                    'request_token' => $requestToken,
                    'request_hmac' => $requestHmac,
                    'nonce' => $nonce,
                    'token_expiry' => date('Y-m-d H:i:s', time() + 3600)
                ]);

                // Add token to order response
                $order['security_token'] = $requestToken;

                return $order;
            }

            return false;
        } catch (Exception $e) {
            log_message('error', 'Razorpay order creation failed: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Store order security details
     * @param array $data Order security data
     * @return bool Success status
     */
    private function storeOrderSecurityDetails($data)
    {
        try {
            // Prepare GST breakdown for storage
            $gst_breakdown = null;
            if (isset($data['base_amount']) && isset($data['tax_amount'])) {
                $gst_breakdown = json_encode([
                    'base_amount' => $data['base_amount'],
                    'tax_amount' => $data['tax_amount'],
                    'tax_rate' => $data['tax_rate'] ?? 18,
                    'total_amount' => $data['amount']
                ]);
            }

            $insert_data = [
                'order_id' => $data['order_id'],
                'user_id' => $data['user_id'],
                'payment_id' => $data['payment_id'] ?? null,
                'amount' => $data['amount'],
                'status' => 'created',
                'request_token' => $data['request_token'],
                'request_hmac' => $data['request_hmac'],
                'nonce' => $data['nonce'],
                'token_expiry' => $data['token_expiry'],
                'created_at' => date('Y-m-d H:i:s')
            ];

            // Add GST breakdown if available
            if ($gst_breakdown) {
                $insert_data['gst_breakdown'] = $gst_breakdown;
            }

            $this->db->insert('razorpay_orders', $insert_data);

            return true;
        } catch (Exception $e) {
            log_message('error', 'Failed to store order security details: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Verify Razorpay Payment with enhanced security
     * @param array $data Payment verification data
     * @return bool|array Verification status or array with success status and response token
     */
    public function verifyRazorpayPayment($data)
    {
        try {
            // Check if Razorpay keys are configured
            if (!$this->areRazorpayKeysConfigured()) {
                return false;
            }

            require_once APPPATH . '/third_party/vendor/autoload.php';
            $api = new \Razorpay\Api\Api($this->razorpay_key, $this->razorpay_secret);

            // Get JWT and HMAC secrets
            $jwtSecret = $this->getSecurityKey('jwt_secret');
            $hmacSecret = $this->getSecurityKey('hmac_secret');

            if (!$jwtSecret || !$hmacSecret) {
                log_message('error', 'Security keys not found');
                return false;
            }

            // Get order details from database
            $this->db->where('order_id', $data['razorpay_order_id']);
            $query = $this->db->get('razorpay_orders');
            $orderDetails = $query->row_array();

            if (!$orderDetails) {
                log_message('error', 'Order details not found: ' . $data['razorpay_order_id']);
                return false;
            }

            // The bill and payer are the ones this order was created for, and an order settles only once.
            if ((int) $orderDetails['payment_id'] !== (int) $data['payment_id']
                || (int) $orderDetails['user_id'] !== (int) $data['user_id']
                || $orderDetails['status'] === 'completed') {
                log_message('error', 'Order does not match the payment being verified: ' . $data['razorpay_order_id']);
                return false;
            }

            // Verify token expiry
            if (strtotime($orderDetails['token_expiry']) < time()) {
                log_message('error', 'Token expired for order: ' . $data['razorpay_order_id']);
                return false;
            }

            // Verify request token if provided
            if (isset($data['security_token'])) {
                $tokenPayload = validate_jwt($data['security_token'], $jwtSecret);

                if (!$tokenPayload || $tokenPayload['nonce'] !== $orderDetails['nonce']) {
                    log_message('error', 'Invalid security token for order: ' . $data['razorpay_order_id']);
                    return false;
                }
            }

            // Verify Razorpay signature
            $attributes = [
                'razorpay_order_id' => $data['razorpay_order_id'],
                'razorpay_payment_id' => $data['razorpay_payment_id'],
                'razorpay_signature' => $data['razorpay_signature']
            ];

            $api->utility->verifyPaymentSignature($attributes);

            // Create response token and HMAC
            $responsePayload = [
                'razorpay_order_id' => $data['razorpay_order_id'],
                'razorpay_payment_id' => $data['razorpay_payment_id'],
                'nonce' => $orderDetails['nonce'],
                'timestamp' => time()
            ];

            $responseToken = generate_jwt($responsePayload, $jwtSecret, 3600);
            $responseHmac = generate_hmac($responsePayload, $hmacSecret);

            // Start transaction
            $this->db->trans_start();

            // Get GST breakdown from order details
            $gst_breakdown = null;
            if (isset($orderDetails['gst_breakdown']) && !empty($orderDetails['gst_breakdown'])) {
                $gst_breakdown = json_decode($orderDetails['gst_breakdown'], true);
            }

            // Update order security details
            $this->db->where('order_id', $data['razorpay_order_id']);
            $this->db->update('razorpay_orders', [
                'status' => 'completed',
                'response_token' => $responseToken,
                'response_hmac' => $responseHmac,
                'updated_at' => date('Y-m-d H:i:s')
            ]);

            // Insert into online_payments with GST breakdown
            $payment_details_data = [
                'razorpay_payment_id' => $data['razorpay_payment_id'],
                'razorpay_order_id' => $data['razorpay_order_id'],
                'response_token' => $responseToken,
                'response_hmac' => $responseHmac
            ];

            // Add GST breakdown if available
            if ($gst_breakdown) {
                $payment_details_data['gst_breakdown'] = $gst_breakdown;
            }

            $payment_details = json_encode($payment_details_data);

            $created_at = date('Y-m-d H:i:s');

            $this->db->insert('online_payments', [
                'payment_id' => $data['payment_id'],
                'transaction_id' => $data['razorpay_payment_id'],
                'order_id' => $data['razorpay_order_id'],
                'status' => 'success',
                'payment_method' => 'Razorpay',
                'payment_details' => $payment_details,
                'created_at' => $created_at
            ]);

            // Update payment_periods with total amount including GST
            $update_data = [
                'payment_status' => 'success',
                'last_payment_date' => $created_at
            ];

            // If we have GST breakdown, update the amount to total (including GST)
            if ($gst_breakdown && isset($gst_breakdown['total_amount'])) {
                $update_data['amount'] = $gst_breakdown['total_amount'];
            }

            $this->db->where('id', $data['payment_id']);
            $this->db->where('user_id', $data['user_id']);
            $this->db->update('payment_periods', $update_data);

            // Check if all payments for this project are now complete
            $this->check_and_update_project_status($data['payment_id']);

            // Complete transaction
            $this->db->trans_complete();

            if ($this->db->trans_status() === FALSE) {
                log_message('error', 'Transaction failed for payment verification: ' . $data['razorpay_payment_id']);
                return false;
            }

            return [
                'success' => true,
                'response_token' => $responseToken
            ];
        } catch (Exception $e) {
            log_message('error', 'Razorpay payment verification failed: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Get users with pending payments for SMS reminders
     * @return array Users with pending payments
     */
    public function get_users_with_pending_payments()
    {
        $this->db->select('u.id, u.first_name, u.last_name, u.phone, pp.amount as pending_amount');
        $this->db->from('users u');
        $this->db->join('payment_periods pp', 'u.id = pp.user_id');
        $this->db->where('pp.payment_status', 'pending');
        $this->db->where('u.phone IS NOT NULL');
        $this->db->where('u.phone !=', '');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Check if all payments for a project are complete and update project status
     * @param int $payment_id The payment period ID that was just completed
     */
    private function check_and_update_project_status($payment_id)
    {
        try {
            // Get the project_order_id for this payment
            $this->db->select('project_order_id, user_id');
            $this->db->where('id', $payment_id);
            $payment_query = $this->db->get('payment_periods');
            $payment_info = $payment_query->row_array();

            if (!$payment_info) {
                log_message('error', 'Payment info not found for payment_id: ' . $payment_id);
                return false;
            }

            $project_order_id = $payment_info['project_order_id'];
            $user_id = $payment_info['user_id'];

            // A monthly SEO service stays active after each paid month.
            $service = $this->db->select('service_type')->get_where('project_orders', ['id' => $project_order_id])->row_array();
            if ($service && $service['service_type'] === 'seo') {
                return true;
            }

            // Check if all payments for this project are successful
            $this->db->select('COUNT(*) as total_payments, SUM(CASE WHEN payment_status = "success" THEN 1 ELSE 0 END) as success_payments');
            $this->db->from('payment_periods');
            $this->db->where('project_order_id', $project_order_id);
            $this->db->where('user_id', $user_id);
            $query = $this->db->get();
            $payment_status = $query->row_array();

            // If all payments are successful, update project status to 'success'
            if ($payment_status['total_payments'] > 0 &&
                $payment_status['total_payments'] == $payment_status['success_payments']) {

                // Update project status to success
                $this->db->where('id', $project_order_id);
                $this->db->where('user_id', $user_id);
                $this->db->update('project_orders', [
                    'project_status' => 'success'
                ]);

                log_message('info', "Project status updated to 'success' for project_order_id: {$project_order_id}, user_id: {$user_id}");
                return true;
            }

            return false;
        } catch (Exception $e) {
            log_message('error', 'Error checking/updating project status: ' . $e->getMessage());
            return false;
        }
    }

    /* ============================================
     * CASHFREE PAYMENT METHODS
     * ============================================ */

    /**
     * Store Cashfree Order Details
     * @param array $data Order data
     * @return bool Success status
     */
    public function storeCashfreeOrder($data)
    {
        try {
            // Check if cashfree_orders table exists, if not create it dynamically
            if (!$this->db->table_exists('cashfree_orders')) {
                log_message('info', 'Creating cashfree_orders table');
                $this->createCashfreeOrdersTable();
            }

            $this->db->insert('cashfree_orders', [
                'order_id' => $data['order_id'],
                'payment_id' => $data['payment_id'],
                'user_id' => $data['user_id'],
                'base_amount' => $data['base_amount'],
                'tax_amount' => $data['tax_amount'],
                'total_amount' => $data['total_amount'],
                'cashfree_order_id' => $data['cashfree_order_id'],
                'payment_session_id' => $data['payment_session_id'],
                'status' => 'created',
                'created_at' => $data['created_at']
            ]);

            return true;
        } catch (Exception $e) {
            log_message('error', 'Failed to store Cashfree order: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Get Cashfree Order by Order ID
     * @param string $order_id
     * @return array|null
     */
    public function getCashfreeOrderByOrderId($order_id)
    {
        try {
            $this->db->where('order_id', $order_id);
            $query = $this->db->get('cashfree_orders');
            return $query->row_array();
        } catch (Exception $e) {
            log_message('error', 'Failed to get Cashfree order: ' . $e->getMessage());
            return null;
        }
    }

    /**
     * Update Payment Status
     * @param int $payment_id
     * @param string $status
     * @param string $transaction_id
     * @param string $gateway Payment gateway (razorpay or cashfree)
     * @return bool Success status
     */
    public function updatePaymentStatus($payment_id, $status, $transaction_id, $gateway = 'cashfree')
    {
        try {
            // Start transaction
            $this->db->trans_start();

            $created_at = date('Y-m-d H:i:s');

            // Get Cashfree order details to get GST breakdown
            $gst_breakdown = null;
            if ($gateway === 'cashfree') {
                $this->db->where('payment_id', $payment_id);
                $cashfree_order = $this->db->get('cashfree_orders')->row_array();
                if ($cashfree_order) {
                    $gst_breakdown = [
                        'base_amount' => $cashfree_order['base_amount'],
                        'tax_amount' => $cashfree_order['tax_amount'],
                        'total_amount' => $cashfree_order['total_amount']
                    ];
                }
            }

            // Determine payment method display name
            $payment_method_name = ($gateway === 'cashfree') ? 'Cashfree' : 'Razorpay';

            // Insert into online_payments
            $payment_data = [
                'payment_id' => $payment_id,
                'transaction_id' => $transaction_id,
                'order_id' => $transaction_id,
                'status' => 'success',
                'payment_method' => $payment_method_name,
                'created_at' => $created_at
            ];

            // Add GST breakdown to payment_details if available
            if ($gst_breakdown) {
                $payment_data['payment_details'] = json_encode($gst_breakdown);
            }

            $this->db->insert('online_payments', $payment_data);

            // Update payment_periods with total amount including GST
            $update_data = [
                'payment_status' => 'success',
                'last_payment_date' => $created_at
            ];

            // If we have GST breakdown, update the amount to total (including GST)
            if ($gst_breakdown && isset($gst_breakdown['total_amount'])) {
                $update_data['amount'] = $gst_breakdown['total_amount'];
            }

            $this->db->where('id', $payment_id);
            $this->db->update('payment_periods', $update_data);

            // Update cashfree_orders table if this is a Cashfree payment
            if ($gateway === 'cashfree') {
                $this->db->where('payment_id', $payment_id);
                $this->db->update('cashfree_orders', [
                    'status' => 'completed',
                    'updated_at' => $created_at
                ]);
            }

            // Check if all payments for this project are complete
            $this->check_and_update_project_status($payment_id);

            // Complete transaction
            $this->db->trans_complete();

            if ($this->db->trans_status() === FALSE) {
                log_message('error', 'Transaction failed for payment update: ' . $payment_id);
                return false;
            }

            return true;
        } catch (Exception $e) {
            log_message('error', 'Failed to update payment status: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Create Cashfree Orders Table if it doesn't exist
     * @return bool Success status
     */
    private function createCashfreeOrdersTable()
    {
        try {
            $sql = "CREATE TABLE IF NOT EXISTS `cashfree_orders` (
                `id` int(11) NOT NULL AUTO_INCREMENT,
                `order_id` varchar(255) NOT NULL,
                `payment_id` int(11) NOT NULL,
                `user_id` int(11) NOT NULL,
                `base_amount` decimal(10,2) NOT NULL,
                `tax_amount` decimal(10,2) NOT NULL,
                `total_amount` decimal(10,2) NOT NULL,
                `cashfree_order_id` varchar(255) DEFAULT NULL,
                `payment_session_id` varchar(255) DEFAULT NULL,
                `status` varchar(50) DEFAULT 'created',
                `created_at` datetime DEFAULT NULL,
                `updated_at` datetime DEFAULT NULL,
                PRIMARY KEY (`id`),
                UNIQUE KEY `order_id` (`order_id`),
                KEY `payment_id` (`payment_id`),
                KEY `user_id` (`user_id`)
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

            $this->db->query($sql);
            log_message('info', 'Cashfree orders table created successfully');
            return true;
        } catch (Exception $e) {
            log_message('error', 'Failed to create Cashfree orders table: ' . $e->getMessage());
            return false;
        }
    }

    public function get_tax_rate_for_payment($paymentId)
    {
        $row = $this->db->select('po.gst_applicable')
            ->from('payment_periods pp')
            ->join('project_orders po', 'po.id = pp.project_order_id')
            ->where('pp.id', $paymentId)
            ->get()
            ->row_array();

        return ($row && (int) $row['gst_applicable'] === 0) ? 0.0 : 18.0;
    }
}
