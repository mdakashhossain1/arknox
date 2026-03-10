<?php
defined('BASEPATH') or exit('No direct script access allowed');

require_once APPPATH . '/third_party/vendor/autoload.php';
use Razorpay\Api\Api;

class StorePayment extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model(['Store_model', 'PaymentModel', 'Settings_model', 'User_model']);
        $this->load->library(['cart', 'email']);
        $this->load->helper(['url', 'mail']);
    }

    public function create_order()
    {
        $this->output->set_content_type('application/json');
        
        // Check if user is logged in
        if (!$this->session->userdata('id')) {
            $this->output->set_output(json_encode(['error' => 'Please login to proceed']));
            return;
        }
        
        // Check if cart is not empty
        if ($this->cart->total_items() == 0) {
            $this->output->set_output(json_encode(['error' => 'Cart is empty']));
            return;
        }
        
        $user_id = $this->session->userdata('id');
        $cart_contents = $this->cart->contents();
        $subtotal = $this->cart->total();

        // Get tax information from POST data
        $tax_rate = $this->input->post('tax_rate') ?: 18; // Default to 18% if not provided
        $tax_amount = $this->input->post('tax_amount') ?: ($subtotal * $tax_rate) / 100;
        $total_amount = $this->input->post('total_with_tax') ?: ($subtotal + $tax_amount);

        // For now, we'll handle single product purchase
        // In future, this can be extended for multiple products
        $cart_item = reset($cart_contents);
        $product_id = $cart_item['id'];
        
        // Check if user already owns this product
        $existing_purchase = $this->Store_model->verify_user_purchase($user_id, $product_id);
        if ($existing_purchase) {
            $this->output->set_output(json_encode(['error' => 'You already own this product']));
            return;
        }
        
        // Get product details
        $product = $this->Store_model->get_product_by_id($product_id);
        if (!$product) {
            $this->output->set_output(json_encode(['error' => 'Product not found']));
            return;
        }
        
        // Calculate GST breakdown (18% GST)
        $gst_rate = 18.00;
        $base_amount = $total_amount / (1 + ($gst_rate / 100)); // Amount before GST
        $gst_amount = $total_amount - $base_amount; // GST amount

        // Create order in database
        $order_data = [
            'user_id' => $user_id,
            'product_id' => $product_id,
            'product_title' => $product['title'],
            'price' => $product['price'], // Base price only
            'total_amount' => $total_amount, // Total amount including GST
            'payment_method' => 'razorpay',
            'payment_status' => 'pending',
            'order_status' => 'processing'
        ];
        
        $order_id = $this->Store_model->create_order($order_data);
        
        if (!$order_id) {
            $this->output->set_output(json_encode(['error' => 'Failed to create order']));
            return;
        }
        
        // Prepare Razorpay order data
        $razorpay_order_data = [
            'amount' => $total_amount,
            'user_id' => $user_id,
            'order_reference' => 'store_order_' . $order_id
        ];
        
        // Load JWT and HMAC helpers
        $this->load->helper(['jwt_helper', 'hmac_helper']);
        
        // Create Razorpay order
        $razorpay_order = $this->PaymentModel->createRazorpayOrder($razorpay_order_data);
        
        if ($razorpay_order) {
            // Update order with Razorpay order ID
            $this->Store_model->update_order($order_id, [
                'razorpay_order_id' => $razorpay_order['id']
            ]);
            
            // Get active Razorpay key based on environment
            $active_keys = $this->Settings_model->get_active_razorpay_keys();
            $razorpay_key = $active_keys['key_id'];

            if (empty($razorpay_key)) {
                $this->load->config('config');
                $razorpay_key = $this->config->item('razorpay_key_id') ?: '';
            }
            
            $this->output->set_output(json_encode([
                'order_id' => $razorpay_order['id'],
                'amount' => $razorpay_order['amount'],
                'key' => $razorpay_key,
                'security_token' => $razorpay_order['security_token'],
                'name' => $this->session->userdata('first_name') . ' ' . $this->session->userdata('last_name'),
                'email' => $this->session->userdata('email'),
                'phone_number' => $this->session->userdata('phone') ?? '',
                'store_order_id' => $order_id,
                'product_title' => $product['title']
            ]));
        } else {
            $this->output->set_output(json_encode(['error' => 'Failed to create payment order']));
        }
    }

    public function verify_payment()
    {
        $this->output->set_content_type('application/json');
        
        // Get JSON input
        $input = json_decode(file_get_contents('php://input'), true);
        
        // Validate required parameters
        if (!isset($input['razorpay_payment_id']) || !isset($input['razorpay_order_id']) ||
            !isset($input['razorpay_signature']) || !isset($input['store_order_id'])) {
            $this->output->set_output(json_encode(['error' => 'Missing required parameters']));
            return;
        }
        
        $store_order_id = $input['store_order_id'];
        
        // Get order details
        $order = $this->Store_model->get_order_by_id($store_order_id);
        if (!$order) {
            $this->output->set_output(json_encode(['error' => 'Order not found']));
            return;
        }
        
        // Verify Razorpay payment
        try {
            $active_keys = $this->Settings_model->get_active_razorpay_keys();
            $api = new Api($active_keys['key_id'], $active_keys['key_secret']);
            
            $attributes = [
                'razorpay_order_id' => $input['razorpay_order_id'],
                'razorpay_payment_id' => $input['razorpay_payment_id'],
                'razorpay_signature' => $input['razorpay_signature']
            ];
            
            $api->utility->verifyPaymentSignature($attributes);
            
            // Payment verified successfully
            $update_data = [
                'payment_status' => 'completed',
                'order_status' => 'completed',
                'transaction_id' => $input['razorpay_payment_id'],
                'razorpay_payment_id' => $input['razorpay_payment_id'],
                'download_expires_at' => date('Y-m-d H:i:s', strtotime('+1 year')) // 1 year access
            ];
            
            $this->Store_model->update_order($store_order_id, $update_data);
            
            // Clear cart
            $this->cart->destroy();
            
            // Send confirmation email
            $this->send_purchase_confirmation_email($order, $input['razorpay_payment_id']);

            // Send thank you SMS using DLT template (197636)
            $this->send_purchase_confirmation_sms($order);

            // Increment product download count
            $this->Store_model->increment_downloads($order['product_id']);
            
            $this->output->set_output(json_encode([
                'success' => true,
                'message' => 'Payment successful',
                'order_id' => $store_order_id,
                'redirect_url' => base_url('users/purchased-products')
            ]));
            
        } catch (Exception $e) {
            // Payment verification failed
            $this->Store_model->update_order($store_order_id, [
                'payment_status' => 'failed',
                'order_status' => 'cancelled'
            ]);

            // Send payment failed SMS using DLT template (197637)
            $this->send_payment_failed_sms($order);

            log_message('error', 'Store payment verification failed: ' . $e->getMessage());
            $this->output->set_output(json_encode(['error' => 'Payment verification failed']));
        }
    }

    public function download($order_id, $file_id)
    {
        // Check if user is logged in
        if (!$this->session->userdata('id')) {
            show_error('Access denied', 403);
        }
        
        $user_id = $this->session->userdata('id');
        
        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);
        
        if (!$order || $order['user_id'] != $user_id || $order['payment_status'] != 'completed') {
            show_error('Access denied', 403);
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
        
        // Log download
        $download_data = [
            'order_id' => $order_id,
            'user_id' => $user_id,
            'product_id' => $order['product_id'],
            'file_id' => $file_id,
            'download_token' => bin2hex(random_bytes(16)),
            'ip_address' => $this->input->ip_address(),
            'user_agent' => $this->input->user_agent()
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

    private function send_purchase_confirmation_email($order, $transaction_id)
    {
        try {
            // Load PDF helper
            $this->load->helper('pdf');

            // Calculate GST breakdown
            $total_amount = $order['total_amount'];
            $base_amount = isset($order['subtotal']) && $order['subtotal'] > 0 ? $order['subtotal'] : ($total_amount / 1.18);
            $gst_amount = isset($order['tax_amount']) && $order['tax_amount'] > 0 ? $order['tax_amount'] : ($total_amount - $base_amount);

            // Calculate GST breakdown for email
            $base_amount = $order['price'];
            $gst_rate = 18.0;
            $gst_amount = round($base_amount * ($gst_rate / 100), 2);
            $total_amount = $base_amount + $gst_amount;

            $data = [
                'user_name' => $order['first_name'],
                'product_title' => $order['product_title'],
                'order_number' => $order['order_number'],
                'transaction_id' => $transaction_id,
                'amount' => number_format($total_amount, 2),
                'base_amount' => number_format($base_amount, 2),
                'gst_amount' => number_format($gst_amount, 2),
                'gst_rate' => '18',
                'currency' => 'INR',
                'purchase_date' => date('F j, Y, g:i a'),
                'download_url' => base_url('users/purchased-products'),
                'dashboard_url' => base_url('users/dashboard')
            ];

            // Generate PDF invoice
            $pdf_path = null;
            $attachments = [];

            try {
                $pdf_path = generate_store_invoice_pdf($order);
                if ($pdf_path && file_exists($pdf_path)) {
                    $attachments[] = $pdf_path;
                    log_message('info', 'PDF invoice generated and will be attached: ' . $pdf_path);
                } else {
                    log_message('warning', 'Failed to generate PDF invoice for order: ' . $order['order_number']);
                }
            } catch (Exception $pdf_e) {
                log_message('error', 'Exception while generating PDF invoice: ' . $pdf_e->getMessage());
            }

            // Send email with PDF attachment
            $result = send_template_mail(
                $order['email'],
                'Purchase Confirmation - ' . $order['product_title'],
                'emails/store_purchase_confirmation',
                $data,
                'ArKnox Store',
                $attachments  // Pass attachments array
            );

            // Clean up temporary PDF file
            if ($pdf_path) {
                cleanup_temp_pdf($pdf_path);
            }

            return $result;

        } catch (Exception $e) {
            log_message('error', 'Failed to send purchase confirmation email: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Send purchase confirmation SMS using DLT template (197636)
     */
    private function send_purchase_confirmation_sms($order)
    {
        try {
            // Check if user has phone number
            if (empty($order['phone'])) {
                log_message('info', 'No phone number available for SMS confirmation. Order: ' . $order['order_number']);
                return false;
            }

            // Load SMS library and helper
            $this->load->library('sms_lib');
            $this->load->helper('sms');

            // Get user's name
            $username = !empty($order['first_name']) ? $order['first_name'] : 'Customer';

            // Format amount - just the total amount without rupee symbol
            $amount = number_format($order['total_amount'], 2);

            // Send thank you for shopping SMS using DLT template (197636)
            $result = $this->sms_lib->send_thank_you_shopping($order['phone'], $username, $amount);

            if ($result) {
                log_message('info', "Purchase confirmation SMS sent to {$order['phone']} for order {$order['order_number']}");
                return true;
            } else {
                log_message('error', "Failed to send purchase confirmation SMS to {$order['phone']} for order {$order['order_number']}");
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_purchase_confirmation_sms: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Send payment failed SMS using DLT template (197637)
     */
    private function send_payment_failed_sms($order)
    {
        try {
            // Check if user has phone number
            if (empty($order['phone'])) {
                log_message('info', 'No phone number available for payment failed SMS. Order: ' . $order['order_number']);
                return false;
            }

            // Load SMS library and helper
            $this->load->library('sms_lib');
            $this->load->helper('sms');

            // Get user's name
            $username = !empty($order['first_name']) ? $order['first_name'] : 'Customer';

            // Format amount - just the total amount without rupee symbol
            $amount = number_format($order['total_amount'], 2);

            // Send payment failed SMS using DLT template (197637)
            $result = $this->sms_lib->send_payment_failed($order['phone'], $username, $amount);

            if ($result) {
                log_message('info', "Payment failed SMS sent to {$order['phone']} for order {$order['order_number']}");
                return true;
            } else {
                log_message('error', "Failed to send payment failed SMS to {$order['phone']} for order {$order['order_number']}");
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_payment_failed_sms: ' . $e->getMessage());
            return false;
        }
    }
}
