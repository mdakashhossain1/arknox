<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * SMS Test Controller
 * 
 * Controller for testing SMS functionality with Fast2SMS DLT templates
 */
class SmsTest extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->library('sms_lib');
        $this->load->helper('sms');
        $this->load->helper('layout');
        
        // Check if user is logged in as admin (you may want to add proper authentication)
        // For now, we'll allow access for testing purposes
    }

    private function _render_admin($view, $data = array())
    {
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
     * Display SMS test interface
     */
    public function index()
    {
        $data['title'] = 'SMS Test Interface';
        $data['templates'] = $this->sms_lib->get_templates();
        
        $this->_render_admin('admin/sms_test', $data);
    }

    /**
     * Test birthday wish SMS
     */
    public function test_birthday_wish()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');

        if (empty($phone) || empty($username)) {
            echo json_encode(['success' => false, 'error' => 'Phone and username are required']);
            return;
        }

        $result = send_birthday_sms($phone, $username);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Birthday wish SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send birthday wish SMS']);
        }
    }

    /**
     * Test thank you for shopping SMS
     */
    public function test_thank_you_shopping()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = send_thank_you_shopping_sms($phone, $username, $amount);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Thank you shopping SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send thank you shopping SMS']);
        }
    }

    /**
     * Test payment failed SMS
     */
    public function test_payment_failed()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = send_payment_failed_sms($phone, $username, $amount);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Payment failed SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send payment failed SMS']);
        }
    }

    /**
     * Test project payment received SMS
     */
    public function test_project_payment_received()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = send_project_payment_received_sms($phone, $username, $amount);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Project payment received SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send project payment received SMS']);
        }
    }

    /**
     * Test pending payment notification SMS
     */
    public function test_pending_payment()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $amount = $this->input->post('amount');

        if (empty($phone) || empty($username) || empty($amount)) {
            echo json_encode(['success' => false, 'error' => 'Phone, username, and amount are required']);
            return;
        }

        $result = send_pending_payment_sms($phone, $username, $amount);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Pending payment SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send pending payment SMS']);
        }
    }

    /**
     * Test OTP template SMS
     */
    public function test_otp_template()
    {
        $phone = $this->input->post('phone');
        $username = $this->input->post('username');
        $otp = $this->input->post('otp') ?: rand(100000, 999999);

        if (empty($phone) || empty($username)) {
            echo json_encode(['success' => false, 'error' => 'Phone and username are required']);
            return;
        }

        $result = send_otp_template_sms($phone, $username, $otp);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => "OTP template SMS sent successfully. OTP: {$otp}"]);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send OTP template SMS']);
        }
    }

    /**
     * Test custom template SMS
     */
    public function test_custom_template()
    {
        $phone = $this->input->post('phone');
        $template_key = $this->input->post('template_key');
        $variables = $this->input->post('variables'); // JSON string of variables

        if (empty($phone) || empty($template_key)) {
            echo json_encode(['success' => false, 'error' => 'Phone and template key are required']);
            return;
        }

        // Parse variables if provided
        $variables_array = [];
        if (!empty($variables)) {
            $variables_array = json_decode($variables, true);
            if (json_last_error() !== JSON_ERROR_NONE) {
                echo json_encode(['success' => false, 'error' => 'Invalid variables JSON format']);
                return;
            }
        }

        $result = send_sms_template($template_key, $phone, $variables_array);
        
        if ($result) {
            echo json_encode(['success' => true, 'message' => 'Custom template SMS sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send custom template SMS']);
        }
    }
}
