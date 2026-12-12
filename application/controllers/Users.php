<?php
defined('BASEPATH') or exit('No direct script access allowed');

use Razorpay\Api\Api;

class Users extends CI_Controller
{

    public function __construct()
    {
        parent::__construct();
        if (!$this->session->userdata('logged_in') || $this->session->userdata('user_role') != 'user') {
            redirect('login');
        }
        $this->load->model('User_model');
        $this->load->model('ProjectOrderModel');
        $this->load->library('session');
        $this->load->library('upload');
        $this->load->helper('layout');

    }

    /**
     * Render view with master layout
     *
     * This method loads the view content and wraps it in the master layout.
     * It also prepares common data like user information.
     *
     * @param string $view The view file to render
     * @param array $data Data to pass to the view
     * @return void
     */
    private function _render($view, $data = array())
    {
        // Get user data if not already passed
        if (!isset($data['user_data'])) {
            $email = $this->session->userdata('email');
            if ($email) {
                $data['user_data'] = $this->User_model->getUserByEmail($email);
            }
        }

        // Get recent messages for top navigation
        if (!isset($data['unread_messages'])) {
            $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');
            if ($user_id) {
                $this->db->where('user_id', $user_id);
                $this->db->order_by('created_at', 'DESC');
                $this->db->limit(5);
                $data['unread_messages'] = $this->db->get('admin_messages')->result_array();
                $data['unread_messages_count'] = count($data['unread_messages']);
            }
        }

        // Ensure title is set
        if (!isset($data['title'])) {
            $data['title'] = 'User Panel | ARknox';
        }

        // Clear previous content sections
        clear_sections();

        // Load the view content and capture it
        $content = $this->load->view($view, $data, true);

        // Prepare layout data
        $layout_data = array_merge($data, array(
            'content' => get_content() ?: $content,
            'additional_css' => get_css(),
            'additional_js' => get_js() . base_url_script()
        ));

        // Render master layout
        $this->load->view('users/master_layout', $layout_data);
    }

    // Page 1 - User Only
    public function sendmessage()
    {
        $data['title'] = 'Arknox | Send Message';
        $this->_render('users/sendmessage', $data);
    }

    /// ----------- send message --------------------//
    public function send_message()
    {
        // Check if name is set in session; if not, set a default value
        $name = $this->session->userdata('first_name') ? $this->session->userdata('first_name') : 'Anonymous';

        $data = array(
            'username' => $this->session->userdata('username'),
            'email' => $this->session->userdata('email'),
            'name' => $name,  // Use the fallback value
            'message' => $this->input->post('message'),
            'category' => $this->input->post('category'),
            'otherText' => $this->input->post('category') == 'others' ? $this->input->post('otherText') : null,
            'status' => 'unread'
        );

        log_message('debug', 'Message Data: ' . print_r($data, true));

        $result = $this->User_model->save_message($data);

        if ($result) {
            echo json_encode(['status' => 'success']);
        } else {
            log_message('error', 'Failed to insert message.');
            echo json_encode(['status' => 'error']);
        }
    }

    public function get_messages()
    {
        $username = $this->session->userdata('username'); // Get the username from the session
        $messages = $this->User_model->get_user_messages($username); // Pass username to the model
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

    /// ------------ universal delete record ----------------//
    public function delete_record()
    {
        // Get POST data
        $id = $this->input->post('id');
        $table = $this->input->post('table');

        // Validate inputs
        if (empty($id) || empty($table)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'ID and table name are required'
            ]);
            return;
        }

        // Whitelist allowed tables for security
        $allowed_tables = [
            'messages',
            'contact_messages',
            'admin_messages',
            'user_messages'
        ];

        if (!in_array($table, $allowed_tables)) {
            echo json_encode([
                'status' => 'error',
                'message' => 'Invalid table name'
            ]);
            return;
        }

        // Delete the record
        $this->db->where('id', $id);
        $result = $this->db->delete($table);

        if ($result) {
            echo json_encode([
                'status' => 'success',
                'message' => 'Record deleted successfully'
            ]);
        } else {
            echo json_encode([
                'status' => 'error',
                'message' => 'Failed to delete record'
            ]);
        }
    }

    //---------------- adminmessage -----------------//
    public function adminmessage()
    {
        $data['title'] = 'Arknox | Admin Message';
        $this->_render('users/adminmessage', $data);
    }

    // ------------- get user message send by admin ----------------//
    public function get_user_messages_send_by_admin()
    {
        $username = $this->session->userdata('username');
        $this->load->model('User_model');
        $messages = $this->User_model->get_user_messages_send_by_admin($username);
        echo json_encode($messages);
    }

    // --------------- get all messages send by admin show this in the nav top ----------------//
    public function get_unread_messages()
    {
        $this->load->model('Admin_model');
        $messages = $this->Admin_model->get_unread_messages();
        echo json_encode($messages);
    }

    //---------------- open the completed projects -------------------//
    public function competed_projects()
    {
        // Set the page title
        $data['title'] = 'Arknox | Complete Projects';
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $data['projects'] = $this->ProjectOrderModel->get_complete_projects_user($user_id);
        $this->_render('users/complete_projects', $data);
    }

    // -------------------- active projects --------------------//
    public function active_projects()
    {
        // Set the page title
        $data['title'] = 'Arknox | Active Projects';

        // Retrieve the logged-in user's email from the session
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Pass the user's email to the model to fetch completed projects specific to this user
        $data['projects'] = $this->ProjectOrderModel->get_active_projects_user($user_id);

        // Load the view with the projects data
        $this->_render('users/active_projects', $data);
    }

    // ---------------------- hold project -----------------------//
    public function hold_projects()
    {
        // Set the page title
        $data['title'] = 'Arknox | Hold Projects';

        // Retrieve the logged-in user's email from the session
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Pass the user's email to the model to fetch completed projects specific to this user
        $data['projects'] = $this->ProjectOrderModel->get_hold_projects_user($user_id);

        // Load the view with the projects data
        $this->_render('users/hold_projects', $data);
    }

    //------------------------ download invoice ------------------------//
    // public function view_invoice($order_id)
    // {
    //     // Load the order data based on the order ID
    //     $order = $this->ProjectOrderModel->getProjectById($order_id);
    //     // Prepare data for the view
    //     $data = [
    //         'order_id' => $order_id,
    //         'name' => $order['name'],
    //         'project_name' => $order['project_name'],
    //         'project_price' => $order['project_price'],
    //         'address' => $order['address'],
    //         'payment_structure' => $order['payment_structure'],
    //         'created_at' => $order['created_at'],
    //     ];

    //     // Load the invoice template view
    //     $this->load->view('invoices/invoice_template', $data);
    // }


    public function view_invoice($order_id)
    {
        $id = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $order = $this->ProjectOrderModel->getProjectById($order_id);
        $user = $this->User_model->getUserById($id);

        $data = [
            'order_id' => $order_id,
            'first_name' => $user['first_name'],
            'project_name' => $order['project_name'],
            'project_price' => $order['project_price'],
            'address' => $user['address'],
            'payment_structure' => $order['payment_structure'],
            'created_at' => $order['created_at'],
        ];

        $this->load->view('invoices/invoice_template', $data);
    }

    /** PDF invoice for one of the signed-in user's own paid bills. */
    public function payment_invoice($payment_id)
    {
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $payment = $this->db->select('p.*, o.project_name')
            ->from('payment_periods p')
            ->join('project_orders o', 'o.id = p.project_order_id', 'left')
            ->where(['p.id' => (int) $payment_id, 'p.user_id' => (int) $user_id, 'p.payment_status' => 'success'])
            ->get()->row_array();
        if (!$payment) {
            show_404();
        }

        $online = $this->db->select('transaction_id')
            ->where('payment_id', $payment['id'])
            ->order_by('id', 'DESC')->limit(1)
            ->get('online_payments')->row_array();

        $this->load->model('PaymentModel');
        $this->load->helper('pdf');
        $title = !empty($payment['billing_month']) ? $payment['label'] : ($payment['project_name'] ?: 'Project Payment');
        $data = project_payment_invoice_data(
            $this->User_model->getUserById($user_id),
            $payment,
            $this->PaymentModel->get_tax_rate_for_payment($payment['id']),
            $online['transaction_id'] ?? 'PAY-' . $payment['id'],
            $title,
            $online ? 'online' : 'offline'
        );

        $path = generate_project_invoice_pdf($data);
        if (!$path || !file_exists($path)) {
            $this->session->set_flashdata('error', 'Could not create the invoice. Please try again.');
            redirect('users/completed_payment');
        }
        $pdf = file_get_contents($path);
        cleanup_temp_pdf($path);

        $this->output->set_content_type('application/pdf')
            ->set_header('Content-Disposition: attachment; filename="invoice-PAY-' . str_pad($payment['id'], 6, '0', STR_PAD_LEFT) . '.pdf"')
            ->set_output($pdf);
    }

    //----------------------- pending_payment --------------------------//
    public function pending_payment()
    {
        // Set the page title
        $data['title'] = 'Arknox | Payment';

        // Retrieve the logged-in user's email from the session
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Fetch only the pending payments that belong to the logged-in user
        $data['payments'] = $this->ProjectOrderModel->get_pending_payments_by_user($user_id);

        // Get payment statistics for cards
        $data['total_pending_payments'] = $this->ProjectOrderModel->count_pending_payments_by_user($user_id);
        $data['total_completed_payments'] = $this->ProjectOrderModel->count_completed_payments_by_user($user_id);
        $data['total_active_projects'] = $this->ProjectOrderModel->count_active_projects_by_user($user_id);
        $data['total_payment_amount_pending'] = $this->ProjectOrderModel->sum_pending_payment_amount_by_user($user_id);

        // Load the view with the projects data
        $this->_render('users/pending_payment', $data);
    }

    //----------------------- completed_payment --------------------------//
    public function completed_payment()
    {
        // Set the page title
        $data['title'] = 'Arknox | Completed Payments';

        // Retrieve the logged-in user's ID from the session
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Fetch only the completed payments that belong to the logged-in user
        $data['payments'] = $this->ProjectOrderModel->get_completed_payments_by_user($user_id);

        // Get payment statistics for cards
        $data['total_pending_payments'] = $this->ProjectOrderModel->count_pending_payments_by_user($user_id);
        $data['total_completed_payments'] = $this->ProjectOrderModel->count_completed_payments_by_user($user_id);
        $data['total_active_projects'] = $this->ProjectOrderModel->count_active_projects_by_user($user_id);
        $data['total_payment_amount_completed'] = $this->ProjectOrderModel->sum_completed_payment_amount_by_user($user_id);

        // Load the view with the completed payments data
        $this->_render('users/completed_payment', $data);
    }

    //----------------------- cashfree_success --------------------------//
    public function cashfree_success()
    {
        // Set the page title
        $data['title'] = 'Arknox | Payment Success';

        // Get payment details from query parameters
        $data['payment_success'] = $this->input->get('payment_success');
        $data['payment_id'] = $this->input->get('payment_id');
        $data['order_id'] = $this->input->get('order_id');
        $data['total_amount'] = $this->input->get('total_amount');
        $data['base_amount'] = $this->input->get('base_amount');
        $data['tax_amount'] = $this->input->get('tax_amount');
        $data['gateway'] = $this->input->get('gateway');

        // Load the success view
        $this->load->view('users/payment/cashfree_success', $data);
    }

    //----------------------- general_setting   --------------------//
    public function general_setting()
    {
        // Set the page title
        $data['title'] = 'Arknox | Settings';

        // Load session data
        $email = $this->session->userdata('email');

        if ($email) {
            // Fetch user details based on email
            $this->load->model('User_model');
            $data['user'] = $this->User_model->getUserByEmail($email);
        } else {
            $data['user'] = null;
        }

        // Load the view with the projects data
        $this->_render('users/general_setting', $data);
    }

    public function update_user_profile()
    {
        $email = $this->session->userdata('email');
        if (!$email) {
            $this->session->set_flashdata('error', 'User not logged in.');
            redirect('users/general_setting');
            return;
        }

        $this->load->model('User_model');
        $user = $this->User_model->getUserByEmail($email);

        // Check if profile is locked from database
        $profileLocked = isset($user['profile_locked']) && $user['profile_locked'] == 1;

        $data = [];

        // If profile is locked, only allow profile picture updates
        if ($profileLocked) {
            // Check if user is trying to update other fields besides profile picture
            $restrictedFields = ['first_name', 'last_name', 'username', 'gender', 'dob', 'citizenship', 'phone', 'alternate_phone', 'address'];
            $attemptingRestrictedUpdate = false;

            foreach ($restrictedFields as $field) {
                $postValue = $this->input->post($field);
                if (!is_null($postValue) && $postValue !== '' && $postValue !== $user[$field]) {
                    $attemptingRestrictedUpdate = true;
                    break;
                }
            }

            if ($attemptingRestrictedUpdate) {
                $this->session->set_flashdata('error', 'Profile information is locked. Only profile picture can be changed.');
                redirect('users/general_setting');
                return;
            }
        } else {
            // Validate required fields
            $requiredFields = ['first_name', 'last_name', 'dob', 'citizenship', 'phone', 'address'];
            foreach ($requiredFields as $field) {
                $value = $this->input->post($field);
                if (empty($value)) {
                    $this->session->set_flashdata('error', 'Please fill in all required fields.');
                    redirect('users/general_setting');
                    return;
                }
            }

            // Collect only submitted (non-empty) fields if KYC not uploaded
            $fields = ['first_name', 'last_name', 'username', 'gender', 'dob', 'citizenship', 'phone', 'alternate_phone', 'address'];
            foreach ($fields as $field) {
                $value = $this->input->post($field);
                if (!is_null($value) && $value !== '') {
                    $data[$field] = $value;
                }
            }

            // Check if phone number is being updated and verify OTP verification
            if (isset($data['phone'])) {
                $phoneVerified = $this->input->post('phoneVerified');

                // If phone number is different from current and not verified, reject update
                if ($data['phone'] !== $user['phone'] && $phoneVerified !== '1') {
                    $this->session->set_flashdata('error', 'Phone number must be verified before updating.');
                    redirect('users/general_setting');
                    return;
                }
            }
        }

        // --- KYC Document Upload ---
        if (!empty($_FILES['kyc_document']['name'])) {
            $config['upload_path'] = './uploads/kyc_documents/';
            $config['allowed_types'] = 'jpg|jpeg|png|pdf';
            $config['max_size'] = 10105;
            $config['file_name'] = uniqid() . '_' . preg_replace('/[^a-zA-Z0-9_.]/', '', $_FILES['kyc_document']['name']);

            $this->upload->initialize($config);

            if ($this->upload->do_upload('kyc_document')) {
                // Delete old KYC document if it exists
                if (!empty($user['kyc_document'])) {
                    $old_kyc = './uploads/kyc_documents/' . $user['kyc_document'];
                    if (file_exists($old_kyc)) {
                        unlink($old_kyc);
                    }
                }

                $uploadData = $this->upload->data();
                $data['kyc_document'] = $uploadData['file_name'];
                // Automatically lock profile when KYC is uploaded
                $data['profile_locked'] = 1;
            } else {
                $this->session->set_flashdata('error', 'KYC document upload failed: ' . $this->upload->display_errors());
                redirect('users/general_setting');
                return;
            }
        }



        // Save to DB if there's anything to update
        if (!empty($data)) {
            $this->load->model('User_model');
            if ($this->User_model->update_user_details($email, $data)) {
                $this->session->set_flashdata('success', 'Profile updated successfully.');
            } else {
                $this->session->set_flashdata('error', 'Failed to update profile.');
            }
        } else {
            $this->session->set_flashdata('error', 'No data provided for update.');
        }

        redirect('users/general_setting');
    }

    /**
     * Test method to manually trigger profile completion notification
     * This can be used for testing purposes
     */
    public function test_profile_completion_notification()
    {
        // Only allow in development environment or for testing
        if (ENVIRONMENT !== 'development') {
            show_404();
            return;
        }

        $user_id = $this->input->get('user_id');
        if (!$user_id) {
            echo "Please provide user_id parameter";
            return;
        }

        $this->load->model('User_model');

        // Get user details
        $user = $this->User_model->get_user_by_id_full($user_id);
        if (!$user) {
            echo "User not found";
            return;
        }

        // Check profile completion
        $completion = $this->User_model->check_profile_completion($user_id);

        echo "<h3>Profile Completion Status for User: " . $user['first_name'] . " " . $user['last_name'] . "</h3>";
        echo "<p><strong>Email:</strong> " . $user['email'] . "</p>";
        echo "<p><strong>Is Complete:</strong> " . ($completion['is_complete'] ? 'Yes' : 'No') . "</p>";
        echo "<p><strong>Completion Percentage:</strong> " . $completion['completion_percentage'] . "%</p>";

        if (!empty($completion['missing_fields'])) {
            echo "<p><strong>Missing Fields:</strong></p><ul>";
            foreach ($completion['missing_fields'] as $field) {
                echo "<li>" . $field['label'] . " (" . $field['field'] . ")</li>";
            }
            echo "</ul>";
        }

        if ($completion['is_complete']) {
            echo "<p style='color: green;'><strong>✅ Profile is complete! Admin notification would be sent.</strong></p>";

            // Manually trigger notification for testing
            if ($this->input->get('send_notification') == '1') {
                // Use reflection to call private method for testing
                $reflection = new ReflectionClass($this->User_model);
                $method = $reflection->getMethod('send_profile_completion_notification');
                $method->setAccessible(true);
                $result = $method->invoke($this->User_model, $user_id);

                if ($result) {
                    echo "<p style='color: green;'><strong>✅ Admin notification sent successfully!</strong></p>";
                } else {
                    echo "<p style='color: red;'><strong>❌ Failed to send admin notification.</strong></p>";
                }
            } else {
                echo "<p><a href='?user_id=" . $user_id . "&send_notification=1'>Click here to send test notification</a></p>";
            }
        } else {
            echo "<p style='color: orange;'><strong>⚠️ Profile is not complete yet.</strong></p>";
        }
    }

    /**
     * Send OTP to phone number for settings update
     */
    public function send_phone_otp_settings()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        // Check if user is logged in
        $email = $this->session->userdata('email');
        if (!$email) {
            echo json_encode(['success' => false, 'error' => 'User not logged in.']);
            return;
        }

        $phone = $this->input->post('phone');

        // Validate phone number
        if (empty($phone) || !preg_match('/^\d{10}$/', $phone)) {
            echo json_encode(['success' => false, 'error' => 'Invalid phone number format.']);
            return;
        }

        // Load models
        $this->load->model('User_model');
        $this->load->model('PhoneOtp_model');

        // Get current user details
        $user = $this->User_model->getUserByEmail($email);

        // Check if phone number is different from current user's phone
        if ($phone === $user['phone']) {
            echo json_encode(['success' => false, 'error' => 'This is your current phone number.']);
            return;
        }

        // Check if phone already exists for another user
        if ($this->User_model->is_user_exists('phone', $phone)) {
            echo json_encode(['success' => false, 'error' => 'Phone number already registered with another account.']);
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
        $username = !empty($user['first_name']) ? $user['first_name'] : 'User';
        $sms_sent = $this->send_sms_otp($phone, $otp, $username);

        if ($sms_sent) {
            log_message('info', 'Settings OTP sent successfully to phone: ' . $phone);
            echo json_encode(['success' => true, 'message' => 'OTP sent successfully to your phone.']);
        } else {
            // Delete the stored OTP if SMS failed
            $this->PhoneOtp_model->delete_otp($phone);
            log_message('error', 'Failed to send settings OTP to phone: ' . $phone);
            echo json_encode(['success' => false, 'error' => 'Failed to send OTP. Please try again.']);
        }
    }

    /**
     * Verify phone OTP for settings update
     */
    public function verify_phone_otp_settings()
    {
        // Check if request is POST
        if ($this->input->method() !== 'post') {
            echo json_encode(['success' => false, 'error' => 'Invalid request method.']);
            return;
        }

        // Check if user is logged in
        $email = $this->session->userdata('email');
        if (!$email) {
            echo json_encode(['success' => false, 'error' => 'User not logged in.']);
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

        // Load model
        $this->load->model('PhoneOtp_model');

        // Verify OTP
        if ($this->PhoneOtp_model->validate_otp($phone, $otp)) {
            // Mark phone as verified in session for settings update
            $this->PhoneOtp_model->mark_phone_verified($phone);

            // Delete the OTP after successful verification
            $this->PhoneOtp_model->delete_otp($phone);

            log_message('info', 'Settings Phone OTP verified successfully for: ' . $phone . ' - OTP deleted and phone marked as verified');
            echo json_encode(['success' => true, 'message' => 'Phone number verified successfully.']);
        } else {
            log_message('warning', 'Invalid settings OTP attempt for phone: ' . $phone);
            echo json_encode(['success' => false, 'error' => 'Invalid or expired OTP.']);
        }
    }

    /**
     * Send OTP SMS using DLT Template (197640)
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


    /**
     * Change user password with proper validation
     */
    public function change_password()
    {
        // Check if user is logged in
        $email = $this->session->userdata('email');
        if (!$email) {
            $this->session->set_flashdata('error', 'User not logged in.');
            redirect('users/general_setting');
            return;
        }

        // Check if request is POST
        if ($this->input->method() !== 'post') {
            $this->session->set_flashdata('error', 'Invalid request method.');
            redirect('users/general_setting');
            return;
        }

        // Get form data
        $current_password = $this->input->post('current_password');
        $new_password = $this->input->post('new_password');
        $confirm_password = $this->input->post('confirm_password');

        // Validate inputs
        if (empty($current_password) || empty($new_password) || empty($confirm_password)) {
            $this->session->set_flashdata('error', 'All password fields are required.');
            redirect('users/general_setting');
            return;
        }

        // Check if new passwords match
        if ($new_password !== $confirm_password) {
            $this->session->set_flashdata('error', 'New passwords do not match.');
            redirect('users/general_setting');
            return;
        }

        // Validate password strength
        if (strlen($new_password) < 8) {
            $this->session->set_flashdata('error', 'New password must be at least 8 characters long.');
            redirect('users/general_setting');
            return;
        }

        // Check if new password contains at least one letter and one number
        if (!preg_match('/^(?=.*[A-Za-z])(?=.*\d)/', $new_password)) {
            $this->session->set_flashdata('error', 'New password must contain at least one letter and one number.');
            redirect('users/general_setting');
            return;
        }

        // Load User model
        $this->load->model('User_model');

        // Verify current password
        if (!$this->User_model->verify_current_password($email, $current_password)) {
            $this->session->set_flashdata('error', 'Current password is incorrect.');
            redirect('users/general_setting');
            return;
        }

        // Check if new password is different from current password
        if ($this->User_model->verify_current_password($email, $new_password)) {
            $this->session->set_flashdata('error', 'New password must be different from current password.');
            redirect('users/general_setting');
            return;
        }

        // Hash the new password
        $hashed_password = password_hash($new_password, PASSWORD_BCRYPT);

        // Update password in database
        if ($this->User_model->update_password($email, $hashed_password)) {
            // Log password change
            log_message('info', 'Password changed successfully for user: ' . $email);
            $this->session->set_flashdata('success', 'Password updated successfully!');
        } else {
            log_message('error', 'Failed to update password for user: ' . $email);
            $this->session->set_flashdata('error', 'Failed to update password. Please try again.');
        }

        redirect('users/general_setting');
    }

    //------------------------- User Profile Page -----------------//

    /**
     * User profile page with purchased products and interactions
     */
    public function profile()
    {
        // Set the page title
        $data['title'] = 'Arknox | My Profile';

        // Load session data
        $email = $this->session->userdata('email');
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        if (!$email || !$user_id) {
            redirect('login');
            return;
        }

        // Load models
        $this->load->model('User_model');
        $this->load->model('Store_model');

        // Get user details
        $data['user'] = $this->User_model->getUserByEmail($email);

        // Check profile completion for KYC requirements
        $data['profile_completion'] = $this->User_model->check_profile_completion($user_id);

        // Get purchased products
        $data['purchased_products'] = $this->Store_model->get_user_orders($user_id);

        // Get purchase statistics
        $data['purchase_stats'] = $this->Store_model->get_user_purchase_stats($user_id);

        // Get download history
        $data['download_history'] = $this->Store_model->get_download_history($user_id);

        // Get recent activity
        $data['recent_activity'] = $this->Store_model->get_user_recent_activity($user_id);

        // Load the view
        $this->_render('users/profile', $data);
    }

    /**
     * Get recent activity via AJAX
     */
    public function get_recent_activity()
    {
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        if (!$user_id) {
            echo json_encode(['success' => false, 'message' => 'User not logged in']);
            return;
        }

        $this->load->model('Store_model');
        $recent_activity = $this->Store_model->get_user_recent_activity($user_id);

        $html = '';
        if (!empty($recent_activity)) {
            foreach ($recent_activity as $activity) {
                $html .= '<div class="activity-item">';
                $html .= '<div class="d-flex align-items-center">';
                $html .= '<i class="' . $activity['icon'] . ' activity-icon"></i>';
                $html .= '<div class="flex-grow-1">';
                $html .= '<div class="fw-bold">' . htmlspecialchars($activity['title']) . '</div>';
                $html .= '<small class="text-muted">' . date('M j, Y g:i A', strtotime($activity['date'])) . '</small>';
                $html .= '</div>';
                $html .= '<span class="badge bg-' . ($activity['status'] == 'completed' ? 'success' : 'warning') . '">';
                $html .= ucfirst($activity['status']);
                $html .= '</span>';
                $html .= '</div>';
                $html .= '</div>';
            }
        } else {
            $html = '<div class="empty-state">';
            $html .= '<i class="fas fa-history"></i>';
            $html .= '<h3>No Recent Activity</h3>';
            $html .= '<p>Your recent activity will appear here.</p>';
            $html .= '</div>';
        }

        echo json_encode(['success' => true, 'html' => $html]);
    }

    //------------------------- update the user profile picture -----------------//

    /**
     * Profile picture update page
     */
    public function profile_picture_update()
    {
        // Set the page title
        $data['title'] = 'Arknox | Profile Picture Update';

        // Load session data
        $email = $this->session->userdata('email');

        if ($email) {
            // Fetch user details based on email
            $this->load->model('User_model');
            $data['user'] = $this->User_model->getUserByEmail($email);

            // Ensure uploads directory exists
            $upload_dir = './uploads/profile_pictures/';
            if (!is_dir($upload_dir)) {
                mkdir($upload_dir, 0755, true);
            }
        } else {
            $data['user'] = null;
            redirect('login');
        }

        // Render the view with master layout
        $this->_render('users/profile_picture_update', $data);
    }

    /**
     * Handle profile picture upload/update
     */
    public function update_profile_picture()
    {
        $email = $this->session->userdata('email');
        if (!$email) {
            echo json_encode(['success' => false, 'message' => 'User not logged in.']);
            return;
        }

        // Load face validation service
        $this->load->library('Face_validation_service');

        // Get current user data
        $user = $this->User_model->getUserByEmail($email);
        if (!$user) {
            echo json_encode(['success' => false, 'message' => 'User not found.']);
            return;
        }

        // Handle profile picture removal
        if ($this->input->post('action') === 'remove') {
            // Delete current profile picture file if exists
            if (!empty($user['profile_picture'])) {
                $profile_path = './uploads/profile_pictures/' . $user['profile_picture'];
                if (file_exists($profile_path)) {
                    unlink($profile_path);
                }
            }

            // Update database to remove profile picture
            if ($this->User_model->remove_profile_picture($email)) {
                echo json_encode(['success' => true, 'message' => 'Profile picture removed successfully.']);
            } else {
                echo json_encode(['success' => false, 'message' => 'Failed to remove profile picture.']);
            }
            return;
        }

        // Handle profile picture upload
        if (!empty($_FILES['profile_picture']['name'])) {
            // Validate image file first
            $file_validation = $this->face_validation_service->validate_image_file($_FILES['profile_picture']);
            if (!$file_validation['valid']) {
                echo json_encode([
                    'success' => false,
                    'message' => 'Image validation failed: ' . implode(', ', $file_validation['errors'])
                ]);
                return;
            }

            // Validate face detection data if provided
            $face_validation_data = $this->input->post('face_validation_data');
            if ($face_validation_data) {
                $face_data = json_decode($face_validation_data, true);
                if ($face_data && !$face_data['valid']) {
                    echo json_encode([
                        'success' => false,
                        'message' => 'Face validation failed. Please ensure your image contains a clear, single human face.'
                    ]);
                    return;
                }
            }

            // Configure upload settings
            $config['upload_path'] = './uploads/profile_pictures/';
            $config['allowed_types'] = 'jpg|jpeg|png|gif';
            $config['max_size'] = 5120; // 5MB
            $config['max_width'] = 2000;
            $config['max_height'] = 2000;
            $config['file_name'] = 'profile_' . $user['id'] . '_' . time();

            // Create directory if it doesn't exist
            if (!is_dir($config['upload_path'])) {
                mkdir($config['upload_path'], 0755, true);
            }

            $this->upload->initialize($config);

            if ($this->upload->do_upload('profile_picture')) {
                // Delete old profile picture if exists
                if (!empty($user['profile_picture'])) {
                    $old_profile = './uploads/profile_pictures/' . $user['profile_picture'];
                    if (file_exists($old_profile)) {
                        unlink($old_profile);
                    }
                }

                $uploadData = $this->upload->data();
                $new_filename = $uploadData['file_name'];

                // Update database with new profile picture
                if ($this->User_model->update_profile_picture($email, $new_filename)) {
                    echo json_encode([
                        'success' => true,
                        'message' => 'Profile picture updated successfully.',
                        'new_image' => base_url('uploads/profile_pictures/' . $new_filename)
                    ]);
                } else {
                    // Delete uploaded file if database update fails
                    unlink($uploadData['full_path']);
                    echo json_encode(['success' => false, 'message' => 'Failed to update profile picture in database.']);
                }
            } else {
                echo json_encode(['success' => false, 'message' => 'Upload failed: ' . $this->upload->display_errors()]);
            }
        } else {
            echo json_encode(['success' => false, 'message' => 'No file selected.']);
        }
    }

    /**
     * Delete user's own KYC document - DISABLED for compliance
     */
    public function delete_kyc_document()
    {
        // KYC documents cannot be deleted by users once uploaded for compliance and security purposes
        echo json_encode([
            'success' => false,
            'message' => 'KYC documents cannot be deleted once uploaded for compliance and security purposes. Please contact support if you need assistance.'
        ]);
        return;
    }

    /**
     * Send OTP for account deletion
     */
    public function send_delete_account_otp()
    {
        $email = $this->session->userdata('email');
        if (!$email) {
            echo json_encode(['success' => false, 'message' => 'User not logged in.']);
            return;
        }

        // Load required helpers and models
        $this->load->helper('mail');
        $this->load->model('EmailOtp_model');
        $this->load->library('email');

        // Test if mail helper function exists
        if (!function_exists('send_template_mail')) {
            log_message('error', 'send_template_mail function not found');
            echo json_encode(['success' => false, 'message' => 'Email system not properly configured.']);
            return;
        }

        // Test database connection and settings
        try {
            $this->load->model('Settings_model');
            $smtp_settings = $this->Settings_model->get_smtp_settings();
            log_message('debug', 'SMTP settings loaded: ' . json_encode($smtp_settings));
        } catch (Exception $e) {
            log_message('error', 'Failed to load SMTP settings: ' . $e->getMessage());
            echo json_encode(['success' => false, 'message' => 'Database configuration error.']);
            return;
        }

        // Validate CAPTCHA (JavaScript generated)
        $captcha_input = $this->input->post('captcha');
        $captcha_answer = $this->input->post('captcha_answer');

        if (empty($captcha_input) || $captcha_input !== $captcha_answer) {
            echo json_encode(['success' => false, 'message' => 'Invalid CAPTCHA. Please try again.']);
            return;
        }

        // Validate DELETE confirmation
        $delete_confirmation = $this->input->post('delete_confirmation');
        if (strtoupper($delete_confirmation) !== 'DELETE') {
            echo json_encode(['success' => false, 'message' => 'Please type "DELETE" to confirm account deletion.']);
            return;
        }

        // Load EmailOtp model
        $this->load->model('EmailOtp_model');

        // Rate limiting - max 3 OTP requests per hour per email
        $attempts = $this->EmailOtp_model->get_otp_attempts($email, 60);
        if ($attempts >= 3) {
            echo json_encode(['success' => false, 'message' => 'Too many OTP requests. Please try again after 1 hour.']);
            return;
        }

        // Generate OTP
        $otp = $this->EmailOtp_model->generate_otp(6);

        // Store OTP in database with 15 minutes expiry
        if (!$this->EmailOtp_model->store_otp($email, $otp, 15)) {
            echo json_encode(['success' => false, 'message' => 'Failed to generate OTP. Please try again.']);
            return;
        }

        // Send OTP via email
        log_message('debug', 'Attempting to send account deletion OTP to: ' . $email);
        $email_result = $this->send_delete_account_otp_email($email, $otp);

        if ($email_result['success']) {
            log_message('info', 'Account deletion OTP sent successfully to email: ' . $email);
            echo json_encode(['success' => true, 'message' => 'OTP sent successfully to your email address.']);
        } else {
            // Delete the stored OTP if email failed
            $this->EmailOtp_model->delete_otp($email);
            log_message('error', 'Failed to send account deletion OTP to email: ' . $email);
            echo json_encode(['success' => false, 'message' => 'Failed to send the mail. Please try again later.']);
        }
    }

    /**
     * Verify OTP and delete account
     */
    public function verify_delete_account_otp()
    {
        $email = $this->session->userdata('email');
        if (!$email) {
            echo json_encode(['success' => false, 'message' => 'User not logged in.']);
            return;
        }

        $otp = $this->input->post('otp');
        if (empty($otp)) {
            echo json_encode(['success' => false, 'message' => 'Please enter the OTP.']);
            return;
        }

        // Load required helpers and models
        $this->load->helper('mail');
        $this->load->model('EmailOtp_model');
        $this->load->model('User_model');

        // Verify OTP
        if (!$this->EmailOtp_model->validate_otp($email, $otp)) {
            log_message('warning', 'Invalid account deletion OTP attempt for email: ' . $email);
            echo json_encode(['success' => false, 'message' => 'Invalid or expired OTP.']);
            return;
        }

        // Delete the OTP after successful verification
        $this->EmailOtp_model->delete_otp($email);

        // Proceed with account deletion
        $user = $this->User_model->get_user_by_email($email);

        if ($user) {
            // Delete the profile picture
            if (!empty($user['profile_picture'])) {
                $profile_picture_path = './uploads/profile_pictures/' . $user['profile_picture'];
                if (file_exists($profile_picture_path)) {
                    unlink($profile_picture_path);
                }
            }

            // Delete KYC document
            if (!empty($user['kyc_document'])) {
                $kyc_document_path = './uploads/kyc_documents/' . $user['kyc_document'];
                if (file_exists($kyc_document_path)) {
                    unlink($kyc_document_path);
                }
            }

            // Delete user from database
            $deleted = $this->User_model->delete_user_by_email($email);

            if ($deleted) {
                // Send account deletion confirmation email
                $this->send_account_deleted_confirmation_email($email, $user['first_name']);

                // Clear all session data
                $this->session->sess_destroy();

                log_message('info', 'Account deleted successfully for email: ' . $email);
                echo json_encode([
                    'success' => true,
                    'message' => 'Account deleted successfully. You will be redirected to the login page.',
                    'redirect' => base_url('login')
                ]);
            } else {
                echo json_encode(['success' => false, 'message' => 'Failed to delete the account.']);
            }
        } else {
            echo json_encode(['success' => false, 'message' => 'User not found.']);
        }
    }



    /**
     * Send account deletion OTP email
     */
    private function send_delete_account_otp_email($to_email, $otp)
    {
        try {
            // Prepare data for the email template
            $data = [
                'otp' => $otp,
                'expiry_minutes' => 15
            ];

            log_message('debug', 'Preparing to send account deletion OTP email to: ' . $to_email);

            // Send email using the template with user-friendly feedback
            $result = send_template_mail_with_user_feedback(
                $to_email,
                'Account Deletion Verification - ArKnox',
                'emails/account_deletion_otp',
                $data,
                'ArKnox Security'
            );

            if ($result['success']) {
                log_message('info', 'Account deletion OTP email sent successfully to: ' . $to_email);
            } else {
                log_message('error', 'Failed to send account deletion OTP email to: ' . $to_email);
            }

            return $result;
        } catch (Exception $e) {
            log_message('error', 'Exception in send_delete_account_otp_email: ' . $e->getMessage());
            return [
                'success' => false,
                'message' => 'Failed to send the mail due to a system error.'
            ];
        }
    }

    /**
     * Send account deletion confirmation email
     */
    private function send_account_deleted_confirmation_email($to_email, $first_name)
    {
        // Prepare data for the email template
        $data = [
            'first_name' => $first_name,
            'deletion_date' => date('F j, Y \a\t g:i A')
        ];

        // Send email using the template with user-friendly feedback
        $result = send_template_mail_with_user_feedback(
            $to_email,
            'Account Deleted - ArKnox',
            'emails/account_deleted_confirmation',
            $data,
            'ArKnox'
        );

        if (!$result['success']) {
            log_message('error', 'Failed to send account deletion confirmation email: ' . $result['message']);
        }

        return $result['success'];
    }



    public function delete_account()
    {
        // This method is now deprecated - redirect to the new secure deletion process
        echo json_encode([
            'success' => false,
            'message' => 'Please use the secure account deletion process.',
            'show_secure_delete' => true
        ]);
    }

    // ==================== Hosting cost check ====================

    public function cost_probe()
    {
        $data['title']      = 'Check Hosting Cost | ARknox';
        $data['usd_to_inr'] = $this->_get_usd_to_inr_rate();
        $data['probe_code'] = file_get_contents(APPPATH . 'views/users/probe/arknox-probe.txt');

        $this->_render('users/cost_probe', $data);
    }

    public function cost_probe_download()
    {
        $this->load->helper('download');
        force_download('arknox-probe.php', file_get_contents(APPPATH . 'views/users/probe/arknox-probe.txt'));
    }

    // ==================== Database Monitor ====================

    public function db_monitor()
    {
        $user_id     = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $monitor_url = $this->User_model->get_monitor_api_url($user_id);

        $this->load->model('Settings_model');
        $rzp_keys = $this->Settings_model->get_active_razorpay_keys();
        $cf_keys  = $this->Settings_model->get_active_cashfree_keys();

        $data['title']       = 'Database Monitor | ARknox';
        $data['monitor_url'] = $monitor_url ? rtrim($monitor_url, '/') : null;
        $data['rzp_active']  = !empty($rzp_keys['is_active']) && !empty($rzp_keys['key_id']);
        $data['cf_active']   = !empty($cf_keys['is_active'])  && !empty($cf_keys['app_id']);
        $data['cf_mode']     = ($cf_keys['environment'] ?? 'sandbox') === 'live' ? 'production' : 'sandbox';
        $data['usd_to_inr']  = $this->_get_usd_to_inr_rate();

        $this->_render('users/db_monitor', $data);
    }

    // Fetch live USD→INR rate, cached in /tmp for 1 hour.
    // Tries two free APIs; falls back to stale cache, then hardcoded value.
    private function _get_usd_to_inr_rate()
    {
        $cache_file = sys_get_temp_dir() . '/arknox_usd_inr_rate.json';
        $fallback   = 84.0;

        // Return cached rate if still fresh (< 1 hour old)
        if (file_exists($cache_file) && (time() - filemtime($cache_file)) < 3600) {
            $cached = json_decode(file_get_contents($cache_file), true);
            if (!empty($cached['rate']) && (float) $cached['rate'] > 50) {
                return (float) $cached['rate'];
            }
        }

        // Try two free APIs in order
        $apis = [
            [
                'url'    => 'https://open.er-api.com/v6/latest/USD',
                'parser' => fn($d) => $d['rates']['INR'] ?? null,
            ],
            [
                'url'    => 'https://api.frankfurter.app/latest?from=USD&to=INR',
                'parser' => fn($d) => $d['rates']['INR'] ?? null,
            ],
        ];

        foreach ($apis as $api) {
            $ch = curl_init($api['url']);
            curl_setopt_array($ch, [
                CURLOPT_RETURNTRANSFER => true,
                CURLOPT_TIMEOUT        => 5,
                CURLOPT_SSL_VERIFYPEER => false,
                CURLOPT_USERAGENT      => 'ArknoxMonitor/1.0',
            ]);
            $response = curl_exec($ch);
            curl_close($ch);

            if ($response) {
                $data = json_decode($response, true);
                $rate = ($api['parser'])($data);
                if ($rate && (float) $rate > 50) {
                    file_put_contents($cache_file, json_encode(['rate' => $rate, 'fetched_at' => date('c')]));
                    return (float) $rate;
                }
            }
        }

        // Use stale cache rather than hardcoded fallback
        if (file_exists($cache_file)) {
            $cached = json_decode(file_get_contents($cache_file), true);
            if (!empty($cached['rate']) && (float) $cached['rate'] > 50) {
                return (float) $cached['rate'];
            }
        }

        return $fallback;
    }

    public function db_monitor_create_razorpay_order()
    {
        $this->output->set_content_type('application/json');

        $user_id     = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $monitor_url = $this->User_model->get_monitor_api_url($user_id);

        if (!$monitor_url) {
            $this->output->set_output(json_encode(['error' => 'No monitor URL assigned']));
            return;
        }

        $secret = $this->User_model->get_monitor_api_secret($user_id);

        $year  = (int)$this->input->post('year');
        $month = (int)$this->input->post('month');

        if (!$year || !$month) {
            $this->output->set_output(json_encode(['error' => 'Year and month are required']));
            return;
        }

        $invoice = $this->_fetch_monitor_invoice($monitor_url, $year, $month, $secret);
        if (!$invoice) {
            $this->output->set_output(json_encode(['error' => 'Failed to fetch invoice from monitor']));
            return;
        }

        $base_usd    = (float)$invoice['total_usd'];
        if ($base_usd <= 0) {
            $this->output->set_output(json_encode(['error' => 'Invoice amount is zero']));
            return;
        }

        // Convert USD invoice amount to INR before charging
        $usd_to_inr  = $this->_get_usd_to_inr_rate();
        $base_amount = round($base_usd * $usd_to_inr, 2); // INR

        $tax_rate    = 18.0;
        $tax_amount  = round($base_amount * ($tax_rate / 100), 2);
        $total_paise = (int)(($base_amount + $tax_amount) * 100);

        $this->load->model('Settings_model');
        $active_keys  = $this->Settings_model->get_active_razorpay_keys();
        $razorpay_key = $active_keys['key_id'];

        if (empty($razorpay_key)) {
            $this->output->set_output(json_encode(['error' => 'Razorpay not configured']));
            return;
        }

        require_once APPPATH . '/third_party/vendor/autoload.php';
        $api = new Api($razorpay_key, $active_keys['key_secret']);

        try {
            $order = $api->order->create([
                'amount'   => $total_paise,
                'currency' => 'INR',
                'receipt'  => 'dbmon_' . $user_id . '_' . $year . '_' . $month,
                'notes'    => ['year' => $year, 'month' => $month, 'user_id' => $user_id],
            ]);

            $user = $this->User_model->get_user_by_id_full($user_id);

            $this->output->set_output(json_encode([
                'order_id'    => $order['id'],
                'amount'      => $total_paise,
                'base_amount' => $base_amount,
                'tax_rate'    => $tax_rate,
                'tax_amount'  => $tax_amount,
                'key'         => $razorpay_key,
                'name'        => trim(($user['first_name'] ?? '') . ' ' . ($user['last_name'] ?? '')),
                'email'       => $user['email'] ?? '',
                'phone'       => $user['phone'] ?? '',
                'currency'    => 'INR',
                'year'        => $year,
                'month'       => $month,
            ]));
        } catch (\Exception $e) {
            $this->output->set_output(json_encode(['error' => 'Order creation failed: ' . $e->getMessage()]));
        }
    }

    public function db_monitor_verify_razorpay()
    {
        $this->output->set_content_type('application/json');

        $input   = json_decode(file_get_contents('php://input'), true);
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        $monitor_url = $this->User_model->get_monitor_api_url($user_id);
        $secret      = $this->User_model->get_monitor_api_secret($user_id);

        if (!$monitor_url ||
            empty($input['razorpay_payment_id']) ||
            empty($input['razorpay_order_id']) ||
            empty($input['razorpay_signature'])) {
            $this->output->set_output(json_encode(['error' => 'Missing parameters']));
            return;
        }

        $this->load->model('Settings_model');
        $active_keys = $this->Settings_model->get_active_razorpay_keys();

        $expected_sig = hash_hmac('sha256',
            $input['razorpay_order_id'] . '|' . $input['razorpay_payment_id'],
            $active_keys['key_secret']
        );

        if (!hash_equals($expected_sig, $input['razorpay_signature'])) {
            $this->output->set_output(json_encode(['error' => 'Payment verification failed']));
            return;
        }

        require_once APPPATH . '/third_party/vendor/autoload.php';
        try {
            $order = (new Api($active_keys['key_id'], $active_keys['key_secret']))->order->fetch($input['razorpay_order_id']);
            $notes = $order['notes'];
        } catch (\Exception $e) {
            $this->output->set_output(json_encode(['error' => 'Could not verify order']));
            return;
        }

        $year  = (int)($notes['year']  ?? 0);
        $month = (int)($notes['month'] ?? 0);

        if ((int)($notes['user_id'] ?? 0) !== (int)$user_id || !$year || $month < 1 || $month > 12) {
            $this->output->set_output(json_encode(['error' => 'Order does not belong to this invoice']));
            return;
        }

        $marked = $this->_mark_monitor_paid($monitor_url, $year, $month, $secret);

        $this->output->set_output(json_encode(['success' => true, 'marked' => $marked]));
    }

    public function db_monitor_create_cashfree_order()
    {
        ob_start();
        header('Content-Type: application/json');
        $this->output->set_content_type('application/json');

        $user_id     = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $monitor_url = $this->User_model->get_monitor_api_url($user_id);

        if (!$monitor_url) {
            echo json_encode(['error' => 'No monitor URL assigned']); ob_end_flush(); return;
        }

        $secret = $this->User_model->get_monitor_api_secret($user_id);

        $year  = (int)$this->input->post('year');
        $month = (int)$this->input->post('month');

        if (!$year || !$month) {
            echo json_encode(['error' => 'Year and month are required']); ob_end_flush(); return;
        }

        $invoice = $this->_fetch_monitor_invoice($monitor_url, $year, $month, $secret);
        if (!$invoice) {
            echo json_encode(['error' => 'Failed to fetch invoice']); ob_end_flush(); return;
        }

        $base_usd    = (float)$invoice['total_usd'];
        if ($base_usd <= 0) {
            echo json_encode(['error' => 'Invoice amount is zero']); ob_end_flush(); return;
        }

        // Convert USD invoice amount to INR before charging
        $usd_to_inr   = $this->_get_usd_to_inr_rate();
        $base_amount  = round($base_usd * $usd_to_inr, 2); // INR

        $tax_rate     = 18.0;
        $tax_amount   = round($base_amount * ($tax_rate / 100), 2);
        $total_amount = round($base_amount + $tax_amount, 2);

        $this->load->model('Settings_model');
        $active_keys = $this->Settings_model->get_active_cashfree_keys();

        if (!$active_keys['is_active'] || empty($active_keys['app_id'])) {
            echo json_encode(['error' => 'Cashfree not configured']); ob_end_flush(); return;
        }

        $api_url = $active_keys['environment'] === 'live'
            ? 'https://api.cashfree.com/pg/orders'
            : 'https://sandbox.cashfree.com/pg/orders';

        $order_id = 'DBMON_' . $user_id . '_' . $year . '_' . $month . '_' . time();

        $user       = $this->User_model->get_user_by_id_full($user_id);
        $user_name  = trim(($user['first_name'] ?? '') . ' ' . ($user['last_name'] ?? '')) ?: 'Guest';
        $user_email = $user['email'] ?? '';
        $user_phone = !empty($user['phone']) ? $user['phone'] : '0000000000';

        $payload = json_encode([
            'order_id'         => $order_id,
            'order_amount'     => $total_amount,
            'order_currency'   => 'INR',
            'customer_details' => [
                'customer_id'    => 'USER_' . $user_id,
                'customer_name'  => $user_name,
                'customer_email' => $user_email,
                'customer_phone' => $user_phone,
            ],
            'order_meta' => [
                'return_url' => base_url('users/db_monitor_cashfree_return') . '?order_id={order_id}&year=' . $year . '&month=' . $month,
                'notify_url' => base_url('payment/db_monitor_cashfree_webhook'),
            ],
            'order_note' => 'DB Monitor Invoice ' . $year . '-' . str_pad($month, 2, '0', STR_PAD_LEFT),
        ]);

        $ch = curl_init($api_url);
        curl_setopt_array($ch, [
            CURLOPT_POST           => 1,
            CURLOPT_POSTFIELDS     => $payload,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_HTTPHEADER     => [
                'Content-Type: application/json',
                'x-api-version: 2023-08-01',
                'x-client-id: '     . $active_keys['app_id'],
                'x-client-secret: ' . $active_keys['secret_key'],
            ],
        ]);
        $response  = curl_exec($ch);
        $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        curl_close($ch);

        if ($http_code === 200) {
            $result = json_decode($response, true);
            if (empty($result['payment_session_id'])) {
                echo json_encode(['error' => $result['message'] ?? 'Cashfree did not return a payment session']);
                ob_end_flush(); return;
            }
            echo json_encode([
                'success'            => true,
                'order_id'           => $order_id,
                'payment_session_id' => $result['payment_session_id'],
                'base_amount'        => $base_amount,
                'tax_rate'           => $tax_rate,
                'tax_amount'         => $tax_amount,
                'total_amount'       => $total_amount,
                'year'               => $year,
                'month'              => $month,
            ]);
        } else {
            $err = json_decode($response, true);
            echo json_encode(['error' => $err['message'] ?? 'Cashfree order failed']);
        }
        ob_end_flush();
    }

    public function db_monitor_cashfree_return()
    {
        $order_id    = $this->input->get('order_id');
        $year        = (int)$this->input->get('year');
        $month       = (int)$this->input->get('month');
        $user_id     = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $monitor_url = $this->User_model->get_monitor_api_url($user_id);
        $secret      = $this->User_model->get_monitor_api_secret($user_id);

        if (!$order_id || !$monitor_url || !preg_match('/^DBMON_(\d+)_(\d{4})_(\d{1,2})_/', $order_id, $m) || (int)$m[1] !== (int)$user_id) {
            $this->session->set_flashdata('monitor_error', 'Invalid callback parameters.');
            redirect('users/db_monitor');
            return;
        }

        $year  = (int)$m[2];
        $month = (int)$m[3];

        $this->load->model('Settings_model');
        $active_keys = $this->Settings_model->get_active_cashfree_keys();

        $api_url = ($active_keys['environment'] === 'live'
            ? 'https://api.cashfree.com/pg/orders/'
            : 'https://sandbox.cashfree.com/pg/orders/') . $order_id;

        $ch = curl_init($api_url);
        curl_setopt_array($ch, [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 10,
            CURLOPT_HTTPHEADER     => [
                'x-api-version: 2023-08-01',
                'x-client-id: '     . $active_keys['app_id'],
                'x-client-secret: ' . $active_keys['secret_key'],
            ],
        ]);
        $response  = curl_exec($ch);
        $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        curl_close($ch);

        if ($http_code === 200) {
            $order_data = json_decode($response, true);
            if (($order_data['order_status'] ?? '') === 'PAID') {
                $this->_mark_monitor_paid($monitor_url, $year, $month, $secret);
                $this->session->set_flashdata('monitor_success', 'Payment successful! Invoice marked as paid.');
            } else {
                $this->session->set_flashdata('monitor_error', 'Payment was not completed. Please try again.');
            }
        } else {
            $this->session->set_flashdata('monitor_error', 'Could not verify payment status.');
        }

        redirect('users/db_monitor');
    }

    public function db_monitor_proxy()
    {
        $this->output->set_content_type('application/json');

        $user_id     = $this->session->userdata('user_id') ?: $this->session->userdata('id');
        $monitor_url = $this->User_model->get_monitor_api_url($user_id);
        $secret      = $this->User_model->get_monitor_api_secret($user_id);

        if (!$monitor_url) {
            $this->output->set_output(json_encode(['success' => false, 'error' => 'No monitor URL assigned']));
            return;
        }

        $ep     = $this->input->get('ep') ?: 'health';
        $method = strtoupper($this->input->server('REQUEST_METHOD'));

        // Whitelist allowed endpoints
        $allowed = [
            'health',
            'usage', 'usage/daily',
            'invoice', 'invoices',
            'r2/usage', 'r2/usage/daily', 'r2/estimate', 'r2/live', 'r2/summary',
            'redis/usage', 'redis/usage/daily', 'redis/live',
        ];
        if (!in_array($ep, $allowed, true)) {
            $this->output->set_output(json_encode(['success' => false, 'error' => 'Invalid endpoint']));
            return;
        }

        // Build query string for GET params
        $params = $_GET;
        unset($params['ep']);
        $qs  = $params ? '?' . http_build_query($params) : '';
        $url = rtrim($monitor_url, '/') . '/' . $ep . $qs;

        $ch = curl_init($url);
        $headers = ['Accept: application/json'];
        if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;

        if ($method === 'POST') {
            $body = file_get_contents('php://input');
            curl_setopt($ch, CURLOPT_POST, 1);
            curl_setopt($ch, CURLOPT_POSTFIELDS, $body);
            $headers[] = 'Content-Type: application/json';
        }

        curl_setopt_array($ch, [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 15,
            CURLOPT_HTTPHEADER     => $headers,
        ]);

        $response  = curl_exec($ch);
        $http_code = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $curl_err  = curl_error($ch);
        curl_close($ch);

        if ($curl_err) {
            $this->output->set_output(json_encode(['success' => false, 'error' => 'Connection failed: ' . $curl_err]));
            return;
        }

        http_response_code($http_code);
        $this->output->set_output($response ?: json_encode(['success' => false, 'error' => 'Empty response']));
    }

    private function _fetch_monitor_invoice($monitor_url, $year, $month, $secret = null)
    {
        $url     = rtrim($monitor_url, '/') . '/invoice?year=' . $year . '&month=' . $month;
        $headers = ['Accept: application/json'];
        if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;
        $ch  = curl_init($url);
        curl_setopt_array($ch, [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 10,
            CURLOPT_HTTPHEADER     => $headers,
        ]);
        $response = curl_exec($ch);
        curl_close($ch);

        if (!$response) return null;
        $data = json_decode($response, true);
        return ($data['success'] ?? false) ? $data['invoice'] : null;
    }

    private function _mark_monitor_paid($monitor_url, $year, $month, $secret = null)
    {
        $url     = rtrim($monitor_url, '/') . '/invoice/mark-paid';
        $headers = ['Content-Type: application/json', 'Accept: application/json'];
        if ($secret) $headers[] = 'X-Monitor-Token: ' . $secret;
        $ch  = curl_init($url);
        curl_setopt_array($ch, [
            CURLOPT_POST           => 1,
            CURLOPT_POSTFIELDS     => json_encode(['year' => $year, 'month' => $month]),
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => 10,
            CURLOPT_HTTPHEADER     => $headers,
        ]);
        $response = curl_exec($ch);
        curl_close($ch);

        if (!$response) return false;
        $data = json_decode($response, true);
        return $data['success'] ?? false;
    }






}
