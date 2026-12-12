<?php
defined('BASEPATH') OR exit('No direct script access allowed');
class Cron extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->database();
        $this->load->model('User_model');
        $this->load->model('Settings_model');
        $this->load->helper('url');
        $this->load->helper('form');
        $this->load->helper('mail');
    }

    /**
     * Send birthday wishes to users
     *
     * This method should be scheduled to run once daily
     */
    public function send_birthday_wishes() {
        try {
            // Get users with birthdays today
            $birthday_users = $this->User_model->get_users_with_birthday_today();

            if (empty($birthday_users)) {
                echo "No birthdays today.\n";
                return;
            }

            $success_count = 0;
            $error_count = 0;

            foreach ($birthday_users as $user) {
                // Get user's age
                $dob = new DateTime($user['dob']);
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
                    'first_name' => $user['first_name'],
                    'last_name' => $user['last_name'],
                    'age' => $age,
                    'age_suffix' => ordinal_suffix($age),
                    'gif_url' => $random_gif
                ];

                // Prepare email subject
                $subject = "Happy Birthday, {$user['first_name']}! 🎂";

                // Send email using the template with user-friendly error handling
                $email_result = send_template_mail_with_user_feedback($user['email'], $subject, 'emails/birthday_template', $data, 'Arknox Technology');
                if ($email_result['success']) {
                    $success_count++;
                } else {
                    $error_count++;
                    echo "Failed to send birthday email to {$user['email']}: Failed to send the mail\n";
                }
            }

            echo "Birthday emails sent: $success_count, Failed: $error_count\n";
            return true;
        } catch (Exception $e) {
            log_message('error', 'Exception in send_birthday_wishes: ' . $e->getMessage());
            echo "Error: " . $e->getMessage() . "\n";
            return false;
        }
    }

    /**
     * Send payment reminder emails and SMS to users with pending payments
     *
     * This method should be scheduled to run weekly or as needed
     *
     * @return bool Success status
     */
    public function send_payment_reminders() {
        try {
            // Get users with pending payments
            $users_with_pending_payments = $this->User_model->get_users_with_pending_payments();

            if (empty($users_with_pending_payments)) {
                echo "No users with pending payments found.\n";
                return true;
            }

            $email_success_count = 0;
            $email_error_count = 0;
            $sms_success_count = 0;
            $sms_error_count = 0;

            // Limit to last 5 users for SMS reminders
            $users_for_sms = array_slice($users_with_pending_payments, -5);

            foreach ($users_with_pending_payments as $user) {
                // Get detailed pending payment information for this user
                $pending_payments = $this->User_model->get_detailed_pending_payments($user['id']);

                if (empty($pending_payments)) {
                    continue; // Skip if no pending payments (shouldn't happen, but just in case)
                }

                // Prepare data for the email template
                $data = [
                    'first_name' => $user['first_name'],
                    'last_name' => $user['last_name'],
                    'pending_payments' => $pending_payments,
                    'base_url' => base_url()
                ];

                // Prepare email subject
                $subject = "Payment Reminder: You have pending payments";

                // Send email using the template with user-friendly error handling
                $email_result = send_template_mail_with_user_feedback($user['email'], $subject, 'emails/pending_payment_reminder', $data, 'Arknox Technology');
                if ($email_result['success']) {
                    $email_success_count++;
                    echo "Payment reminder email sent to {$user['email']}\n";
                } else {
                    $email_error_count++;
                    echo "Failed to send payment reminder email to {$user['email']}: Failed to send the mail\n";
                }

                // Send SMS reminder only to last 5 users
                if (in_array($user, $users_for_sms) && !empty($user['phone'])) {
                    if ($this->send_payment_reminder_sms($user, $pending_payments)) {
                        $sms_success_count++;
                        echo "Payment reminder SMS sent to {$user['phone']}\n";
                    } else {
                        $sms_error_count++;
                        echo "Failed to send payment reminder SMS to {$user['phone']}\n";
                    }
                }
            }

            echo "Payment reminder emails sent: $email_success_count, Failed: $email_error_count\n";
            echo "Payment reminder SMS sent: $sms_success_count, Failed: $sms_error_count\n";
            return true;
        } catch (Exception $e) {
            log_message('error', 'Exception in send_payment_reminders: ' . $e->getMessage());
            echo "Error: " . $e->getMessage() . "\n";
            return false;
        }
    }

    /**
     * Send payment reminder SMS to a user
     *
     * @param array $user User data including phone number
     * @param array $pending_payments Array of pending payments
     * @return bool Success status
     */
    private function send_payment_reminder_sms($user, $pending_payments) {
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

            // Get username (1st variable)
            $username = !empty($user['first_name']) ? $user['first_name'] : 'User';

            // Format amount without currency symbol (2nd variable) - exactly like CronTest
            $amount_text = number_format($total_amount, 2);

            // Send pending payment SMS using DLT template (197639)
            return $this->sms_lib->send_pending_payment_notification($user['phone'], $username, $amount_text);
        } catch (Exception $e) {
            log_message('error', 'Exception in send_payment_reminder_sms: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Master cron job that runs all scheduled tasks
     *
     * This method should be called via curl from a hosting provider's cron system
     * It will run all scheduled tasks based on their frequency settings
     *
     * @return void
     */
    public function master_cron() {
        // Start output buffering to capture all output
        ob_start();

        try {
            // Load the Cron_model to track job status
            $this->load->model('Cron_model');

            // Get current time
            $current_time = time();
            $current_date = date('Y-m-d H:i:s', $current_time);

            echo "=== Cron Job Started at $current_date ===\n\n";

            // Run birthday wishes (daily)
            $last_birthday_run = $this->Cron_model->get_last_run_time('birthday_wishes');
            if (empty($last_birthday_run) || strtotime($last_birthday_run) < strtotime('-1 day')) {
                echo "Running birthday wishes job...\n";
                $birthday_result = $this->send_birthday_wishes();
                $this->Cron_model->update_job_status('birthday_wishes', $birthday_result);
                echo "Birthday wishes job completed.\n\n";
            } else {
                echo "Skipping birthday wishes job (last run: $last_birthday_run).\n\n";
            }

            // Run payment reminders (configurable frequency)
            $should_run_payment_reminders = $this->should_run_payment_reminders();
            if ($should_run_payment_reminders['should_run']) {
                echo "Running payment reminders job...\n";
                echo "Reminder frequency: {$should_run_payment_reminders['frequency']} days\n";
                echo "Last reminder sent: {$should_run_payment_reminders['last_sent']}\n";
                $payment_result = $this->send_payment_reminders();
                if ($payment_result) {
                    $this->update_payment_reminder_last_sent();
                }
                $this->Cron_model->update_job_status('payment_reminders', $payment_result);
                echo "Payment reminders job completed.\n\n";
            } else {
                echo "Skipping payment reminders job.\n";
                echo "Frequency: {$should_run_payment_reminders['frequency']} days\n";
                echo "Last sent: {$should_run_payment_reminders['last_sent']}\n";
                echo "Next reminder due: {$should_run_payment_reminders['next_due']}\n\n";
            }

            // Cleanup expired remember me tokens (daily)
            $last_cleanup_run = $this->Cron_model->get_last_run_time('remember_token_cleanup');
            if (empty($last_cleanup_run) || strtotime($last_cleanup_run) < strtotime('-1 day')) {
                echo "Running remember token cleanup job...\n";
                $this->load->model('TwoFactor_model');
                $cleanup_result = $this->TwoFactor_model->cleanup_expired_tokens();
                $this->Cron_model->update_job_status('remember_token_cleanup', $cleanup_result);
                echo "Remember token cleanup job completed.\n\n";
            } else {
                echo "Skipping remember token cleanup job (last run: $last_cleanup_run).\n\n";
            }

            // SEO monthly bills: safe to run every time, a month is billed only once
            $this->load->model('Seo_model');
            $seo_bills = $this->Seo_model->generate_due_bills();
            $this->Seo_model->notify_new_bills($seo_bills);
            echo "SEO bills created: " . count($seo_bills) . "\n\n";

            // Add more cron jobs here as needed

            echo "=== Cron Job Completed at " . date('Y-m-d H:i:s') . " ===\n";

            // Get the output and save it to the log
            $output = ob_get_clean();
            $this->Cron_model->save_cron_log($output);

            // If this is a web request, format the output as HTML
            if (!is_cli()) {
                echo '<pre>' . htmlspecialchars($output) . '</pre>';
            } else {
                echo $output;
            }

            return true;
        } catch (Exception $e) {
            // Get the output so far
            $output = ob_get_clean();
            $error_message = "Error: " . $e->getMessage() . "\n";
            $output .= $error_message;

            // Log the error
            log_message('error', 'Exception in master_cron: ' . $e->getMessage());
            $this->Cron_model->save_cron_log($output);

            // If this is a web request, format the output as HTML
            if (!is_cli()) {
                echo '<pre>' . htmlspecialchars($output) . '</pre>';
            } else {
                echo $output;
            }

            return false;
        }
    }

    /**
     * Get the latest cron log
     *
     * @return string Latest cron log
     */
    public function get_latest_log() {
        $this->load->model('Cron_model');
        return $this->Cron_model->get_latest_log();
    }

    /**
     * Check if payment reminders should run based on settings
     *
     * @return array Array with should_run status and related information
     */
    private function should_run_payment_reminders() {
        // Get payment reminder settings
        $reminder_settings = $this->Settings_model->get_payment_reminder_settings();

        // Check if payment reminders are active
        if (!$reminder_settings['is_active']) {
            return [
                'should_run' => false,
                'frequency' => $reminder_settings['frequency_days'],
                'last_sent' => $reminder_settings['last_sent'] ?? 'Never',
                'next_due' => 'Disabled',
                'reason' => 'Payment reminders are disabled'
            ];
        }

        $frequency_days = $reminder_settings['frequency_days'];
        $last_sent = $reminder_settings['last_sent'];

        $should_run = false;
        $next_due = 'Never';

        if (empty($last_sent)) {
            // Never sent before, should run
            $should_run = true;
            $last_sent = 'Never';
        } else {
            // Check if enough time has passed
            $last_sent_timestamp = strtotime($last_sent);
            $current_timestamp = time();
            $days_since_last = floor(($current_timestamp - $last_sent_timestamp) / (24 * 60 * 60));

            if ($days_since_last >= $frequency_days) {
                $should_run = true;
            }

            // Calculate next due date
            $next_due_timestamp = $last_sent_timestamp + $frequency_days * 24 * 60 * 60;
            $next_due = date('Y-m-d H:i:s', $next_due_timestamp);
        }

        return [
            'should_run' => $should_run,
            'frequency' => $frequency_days,
            'last_sent' => $last_sent,
            'next_due' => $next_due
        ];
    }

    /**
     * Update the last sent timestamp for payment reminders
     *
     * @return bool Success status
     */
    private function update_payment_reminder_last_sent() {
        $current_settings = $this->Settings_model->get_payment_reminder_settings();
        $current_settings['last_sent'] = date('Y-m-d H:i:s');

        return $this->Settings_model->update_payment_reminder_settings($current_settings);
    }

    /**
     * Validate cron token to ensure the request is authorized
     *
     * @return bool True if token is valid
     */
    private function _validate_cron_token() {
        $provided_token = $_GET['token'] ?? '';

        // Use the specific cron security token
        $valid_token = '8c6c7cf9698390d2f9e9b0189ff3434d';

        return $provided_token === $valid_token;
    }
}
