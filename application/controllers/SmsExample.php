<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * SMS Example Controller
 * 
 * Examples of how to integrate SMS functionality into your application
 */
class SmsExample extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->helper('sms');
        $this->load->library('sms_lib');
    }

    /**
     * Example: Send birthday wish when user's birthday is today
     */
    public function send_birthday_wishes()
    {
        // This would typically be called from a cron job
        // Get users whose birthday is today
        $this->load->model('User_model');
        $birthday_users = $this->User_model->get_users_with_birthday_today();

        $success_count = 0;
        $error_count = 0;

        foreach ($birthday_users as $user) {
            if (!empty($user['phone'])) {
                if (send_birthday_sms($user['phone'], $user['first_name'])) {
                    $success_count++;
                    log_message('info', "Birthday SMS sent to {$user['first_name']} ({$user['phone']})");
                } else {
                    $error_count++;
                    log_message('error', "Failed to send birthday SMS to {$user['first_name']} ({$user['phone']})");
                }
            }
        }

        echo "Birthday wishes sent: {$success_count} successful, {$error_count} failed\n";
    }

    /**
     * Example: Send thank you SMS after successful purchase
     */
    public function send_purchase_thank_you($user_id, $order_id)
    {
        // Load user and order data
        $this->load->model('User_model');
        $this->load->model('Order_model');
        
        $user = $this->User_model->get_user($user_id);
        $order = $this->Order_model->get_order($order_id);

        if ($user && $order && !empty($user['phone'])) {
            $result = send_thank_you_shopping_sms(
                $user['phone'], 
                $user['first_name'], 
                $order['total_amount']
            );

            if ($result) {
                log_message('info', "Thank you SMS sent to {$user['first_name']} for order {$order_id}");
                return true;
            } else {
                log_message('error', "Failed to send thank you SMS to {$user['first_name']} for order {$order_id}");
                return false;
            }
        }

        return false;
    }

    /**
     * Example: Send payment failed notification
     */
    public function notify_payment_failed($user_id, $payment_amount)
    {
        $this->load->model('User_model');
        $user = $this->User_model->get_user($user_id);

        if ($user && !empty($user['phone'])) {
            $result = send_payment_failed_sms(
                $user['phone'], 
                $user['first_name'], 
                $payment_amount
            );

            if ($result) {
                log_message('info', "Payment failed SMS sent to {$user['first_name']}");
                return true;
            } else {
                log_message('error', "Failed to send payment failed SMS to {$user['first_name']}");
                return false;
            }
        }

        return false;
    }

    /**
     * Example: Send project payment received confirmation
     */
    public function confirm_project_payment($user_id, $payment_amount)
    {
        $this->load->model('User_model');
        $user = $this->User_model->get_user($user_id);

        if ($user && !empty($user['phone'])) {
            $result = send_project_payment_received_sms(
                $user['phone'], 
                $user['first_name'], 
                $payment_amount
            );

            if ($result) {
                log_message('info', "Project payment confirmation SMS sent to {$user['first_name']}");
                return true;
            } else {
                log_message('error', "Failed to send project payment confirmation SMS to {$user['first_name']}");
                return false;
            }
        }

        return false;
    }

    /**
     * Example: Send pending payment reminders
     */
    public function send_pending_payment_reminders()
    {
        // This would typically be called from a cron job
        $this->load->model('User_model');
        $this->load->model('PaymentModel');

        $users_with_pending_payments = $this->PaymentModel->get_users_with_pending_payments();

        $success_count = 0;
        $error_count = 0;

        foreach ($users_with_pending_payments as $user) {
            if (!empty($user['phone'])) {
                $result = send_pending_payment_sms(
                    $user['phone'], 
                    $user['first_name'], 
                    $user['pending_amount']
                );

                if ($result) {
                    $success_count++;
                    log_message('info', "Pending payment SMS sent to {$user['first_name']}");
                } else {
                    $error_count++;
                    log_message('error', "Failed to send pending payment SMS to {$user['first_name']}");
                }
            }
        }

        echo "Pending payment reminders sent: {$success_count} successful, {$error_count} failed\n";
    }

    /**
     * Example: Send OTP using template (alternative to regular OTP)
     */
    public function send_template_otp($phone, $username)
    {
        // Generate OTP
        $otp = rand(100000, 999999);
        
        // Store OTP in database (you would use your existing OTP model)
        // $this->PhoneOtp_model->store_otp($phone, $otp, 10);

        // Send OTP using template
        $result = send_otp_template_sms($phone, $username, $otp);

        if ($result) {
            echo json_encode(['success' => true, 'message' => 'OTP sent successfully']);
        } else {
            echo json_encode(['success' => false, 'error' => 'Failed to send OTP']);
        }
    }

    /**
     * Example: Bulk SMS sending
     */
    public function send_bulk_sms()
    {
        // Example of sending bulk SMS to multiple users
        $users = [
            ['phone' => '9876543210', 'name' => 'John', 'amount' => '1250'],
            ['phone' => '9876543211', 'name' => 'Jane', 'amount' => '2500'],
            // Add more users...
        ];

        $success_count = 0;
        $error_count = 0;

        foreach ($users as $user) {
            if (send_thank_you_shopping_sms($user['phone'], $user['name'], $user['amount'])) {
                $success_count++;
            } else {
                $error_count++;
            }
            
            // Add a small delay to avoid rate limiting
            sleep(1);
        }

        echo "Bulk SMS sent: {$success_count} successful, {$error_count} failed\n";
    }
}
