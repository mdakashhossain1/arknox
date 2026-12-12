<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Admin_model extends CI_Model
{
    // Save message and user information to the database
    public function save_message($message, $user_id, $username, $email, $name)
    {
        $data = [
            'message' => $message,
            'user_id' => $user_id,
            'username' => $username,
            'email' => $email,
            'name' => $name,
        ];
        $this->db->insert('admin_messages', $data);
    }

    //------------ get_messages_send_by_admin--------------//
    public function get_messages_send_by_admin()
    {
        $query = $this->db->get('admin_messages');
        return $query->result_array();
    }

    //---------- delete the messages send by admin --------------------------------//
    public function delete_message($id)
    {
        // Attempt to delete the message
        $this->db->where('id', $id);
        $deleteSuccess = $this->db->delete('admin_messages');

        // Return true if deletion was successful, otherwise false
        return $deleteSuccess ? ['status' => true, 'message' => 'Message successfully deleted.']
            : ['status' => false, 'message' => 'Failed to delete the message.'];
    }

    // ---------------- update the message send by admin ------------------//
    public function update_message($id, $message)
    {
        $this->db->where('id', $id);
        $update = $this->db->update('admin_messages', ['message' => $message]);
        if ($update) {
            return ['status' => true, 'message' => 'Message updated successfully.'];
        } else {
            return ['status' => false, 'message' => 'Failed to update the message.'];
        }
    }

    // --------------- get all messages send by admin show this in the nav top ---------------//
    public function get_unread_messages()
    {
        $this->db->order_by('created_at', 'DESC');
        $this->db->limit(5);
        $query = $this->db->get('admin_messages');
        return $query->result_array();
    }

    //------------------ get the admin settings --------------------------------//
    public function get_all_admins()
    {
        $this->db->select('id, email, username, is_2fa_enabled, google_2fa_secret');
        return $this->db->get('admins')->result_array();
    }

    public function add_admin($data)
    {
        return $this->db->insert('admins', $data);
    }

    public function update_admin($id, $data)
    {
        $this->db->where('id', $id);
        return $this->db->update('admins', $data);
    }

    public function delete_admin($id)
    {
        $this->db->where('id', $id);
        return $this->db->delete('admins');
    }

    //-------------- get all employees -------------------------------//
    public function get_all_employees($limit = null, $offset = null)
    {
        if (!is_null($limit) && !is_null($offset)) {
            $this->db->limit($limit, $offset);
        }
        return $this->db->get('employees')->result_array();
    }

    public function insert_employee($data)
    {
        return $this->db->insert('employees', $data);
    }

    public function update_employee($id, $data)
    {
        $data = $this->security->xss_clean($data);
        $this->db->where('id', $id);
        if ($this->db->update('employees', $data)) {
            return $this->db->affected_rows() > 0;
        } else {
            log_message('error', $this->db->error()['message']);
            return false;
        }
    }

    public function delete_employee($id)
    {
        $this->db->where('id', $id);
        if ($this->db->delete('employees')) {
            return $this->db->affected_rows() > 0;
        } else {
            log_message('error', $this->db->error()['message']);
            return false;
        }
    }

    public function generate_emp_number($position, $start_date)
    {
        $current_year = date('Y');
        $this->db->select_max('id');
        $result = $this->db->get('employees')->row_array();
        $sequence = isset($result['id']) ? $result['id'] + 1 : 1;
        return sprintf('EMP%d%s%s%s', $sequence, $current_year, strtoupper(substr($position, 0, 3)), date('d', strtotime($start_date)));
    }

    public function check_existing_employee($email, $phone)
    {
        $this->db->where('email', $email);
        $this->db->or_where('phone', $phone);
        $query = $this->db->get('employees');

        if ($query->num_rows() > 0) {
            return true;
        }

        return false;
    }

    /* ----------------- get all payments ------------------ */

    /**
     * Get All Pending Payments from offline_payments
     */
    public function get_pending_payments()
    {
        $this->db->select('op.*, u.email as user_email');
        $this->db->from('offline_payments op');
        $this->db->join('users u', 'op.user_id = u.id', 'left');
        $this->db->where('op.status', 'pending');
        $query = $this->db->get();
        return $query->result_array();
    }

    /* ----------------- approve pending payment ------------------ */
    /**
     * Update Payment Status in both offline_payments and payment_periods
     */
    public function update_payment($offline_payment_id, $offline_data, $period_data)
    {
        $this->db->trans_start();

        // Update offline_payments
        $this->db->where('id', $offline_payment_id);
        $this->db->update('offline_payments', $offline_data);

        // Get the payment_id from offline_payments
        $this->db->select('payment_id');
        $this->db->where('id', $offline_payment_id);
        $query = $this->db->get('offline_payments');
        $result = $query->row_array();

        if ($result && isset($result['payment_id'])) {
            // Update payment_periods
            $this->db->where('id', $result['payment_id']);
            $this->db->update('payment_periods', $period_data);

            // Check if all payments for this project are now complete
            $this->check_and_update_project_status($result['payment_id']);
        } else {
            $this->db->trans_rollback();
            return false;
        }

        $this->db->trans_complete();
        return $this->db->trans_status();
    }

    /* ----------------- get all rejected payments ------------------ */
    /**
     * Get All Rejected Payments from offline_payments
     */
    public function get_rejected_payments()
    {
        $this->db->select('op.*, u.email as user_email');
        $this->db->from('offline_payments op');
        $this->db->join('users u', 'op.user_id = u.id', 'left');
        $this->db->where('op.status', 'rejected');
        $query = $this->db->get();
        return $query->result_array();
    }

    /* ----------------- approved payment history ------------------ */
    /**
     * Get All Approved Payments from offline_payments
     */
    public function get_success_payments()
    {
        $this->db->select('op.*, u.email as user_email');
        $this->db->from('offline_payments op');
        $this->db->join('users u', 'op.user_id = u.id', 'left');
        $this->db->where('op.status', 'success');
        $query = $this->db->get();
        return $query->result_array();
    }

    /* ----------------- get all offline payment settings ------------------ */
    /**
     * Get Offline Payment Settings
     */
    public function get_offline_payment_settings()
    {
        $query = $this->db->get('offline_payment_settings');
        return $query->num_rows() > 0 ? $query->row_array() : ['instructions' => '', 'is_active' => 0];
    }

    /**
     * Update Offline Payment Settings
     */
    public function update_offline_payment_settings($data)
    {
        $data['updated_at'] = date('Y-m-d H:i:s');
        $this->db->where('id', 1); // We're always updating the first record
        return $this->db->update('offline_payment_settings', $data);
    }

    /**
     * Get All Pending Payments from payment_periods table
     *
     * @return array Array of pending payments with user information
     */
    public function get_all_pending_payments()
    {
        $this->db->select('pp.*, u.email, u.first_name, u.last_name, po.project_name');
        $this->db->from('payment_periods pp');
        $this->db->join('users u', 'pp.user_id = u.id', 'left');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id', 'left');
        $this->db->where('pp.payment_status', 'pending');
        $this->db->order_by('pp.payment_date', 'ASC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Send payment reminder email to a user
     *
     * @param int $user_id User ID
     * @return bool Success status
     */
    public function send_payment_reminder_email($user_id)
    {
        $this->load->model('User_model');

        // Get user details
        $user = $this->User_model->getUserById($user_id);
        if (!$user) {
            return false;
        }

        // Get pending payments for this user
        $pending_payments = $this->User_model->get_detailed_pending_payments($user_id);
        if (empty($pending_payments)) {
            return false;
        }

        // Prepare data for the email template
        $data = [
            'first_name' => $user['first_name'],
            'last_name' => $user['last_name'],
            'pending_payments' => $pending_payments,
            'currency' => 'INR' // Default currency
        ];

        // Send email using the template
        $subject = "Payment Reminder: You have pending payments";
        return send_template_mail(
            $user['email'],
            $subject,
            'emails/pending_payment_reminder',
            $data,
            'Arknox Technology'
        );
    }

    /**
     * Get All Completed Payments from payment_periods table
     *
     * @return array Array of completed payments with user information and payment method
     */
    public function get_all_completed_payments()
    {
        $this->db->select('pp.*, u.email, u.first_name, u.last_name, po.project_name, op.payment_method, op.transaction_id');
        $this->db->from('payment_periods pp');
        $this->db->join('users u', 'pp.user_id = u.id', 'left');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id', 'left');
        $this->db->join('online_payments op', 'pp.id = op.payment_id', 'left');
        $this->db->where('pp.payment_status', 'success');
        $this->db->order_by('pp.last_payment_date', 'DESC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get Total Revenue (sum of all successful payments)
     *
     * @return float Total revenue amount
     */
    public function get_total_revenue()
    {
        $this->db->select_sum('amount');
        $this->db->from('payment_periods');
        $this->db->where('payment_status', 'success');
        $query = $this->db->get();
        return $query->row()->amount ?? 0;
    }

    /**
     * Get Total Pending Payments Count
     *
     * @return int Count of pending payments
     */
    public function get_total_pending_payments_count()
    {
        $this->db->where('payment_status', 'pending');
        return $this->db->count_all_results('payment_periods');
    }

    /**
     * Get Total Pending Payments Amount
     *
     * @return float Total amount of pending payments
     */
    public function get_total_pending_payments_amount()
    {
        $this->db->select_sum('amount');
        $this->db->from('payment_periods');
        $this->db->where('payment_status', 'pending');
        $query = $this->db->get();
        return $query->row()->amount ?? 0;
    }

    /**
     * Get Total Success Payments Count
     *
     * @return int Count of successful payments
     */
    public function get_total_success_payments_count()
    {
        $this->db->where('payment_status', 'success');
        return $this->db->count_all_results('payment_periods');
    }

    /**
     * Get count of active projects
     *
     * @return int Count of active projects
     */
    public function get_active_projects_count()
    {
        $this->db->where('project_status', 'active');
        return $this->db->count_all_results('project_orders');
    }

    /**
     * Get count of completed projects
     *
     * @return int Count of completed projects
     */
    public function get_completed_projects_count()
    {
        $this->db->where('project_status', 'success');
        return $this->db->count_all_results('project_orders');
    }

    /**
     * Get count of on-hold projects
     *
     * @return int Count of on-hold projects
     */
    public function get_hold_projects_count()
    {
        $this->db->where('project_status', 'hold');
        return $this->db->count_all_results('project_orders');
    }

    /**
     * Get count of offline payments by status
     *
     * @param string $status Payment status (pending, success, rejected)
     * @return int Count of offline payments with the specified status
     */
    public function get_offline_payments_count($status)
    {
        $this->db->where('status', $status);
        return $this->db->count_all_results('offline_payments');
    }

    /**
     * Get total amount of offline payments by status
     *
     * @param string $status Payment status (pending, success, rejected)
     * @return float Total amount of offline payments with the specified status
     */
    public function get_offline_payments_amount($status)
    {
        $this->db->select_sum('amount');
        $this->db->where('status', $status);
        $query = $this->db->get('offline_payments');
        return $query->row()->amount ?? 0;
    }

    /**
     * Get count of online payments by status
     *
     * @param string $status Payment status (pending, success, failed)
     * @return int Count of online payments with the specified status
     */
    public function get_online_payments_count($status)
    {
        $this->db->where('status', $status);
        return $this->db->count_all_results('online_payments');
    }

    /**
     * Get total amount of online payments by status
     *
     * @param string $status Payment status (pending, success, failed)
     * @return float Total amount of online payments with the specified status
     */
    public function get_online_payments_amount($status)
    {
        $this->db->select('op.*, pp.amount');
        $this->db->from('online_payments op');
        $this->db->join('payment_periods pp', 'op.payment_id = pp.id', 'left');
        $this->db->where('op.status', $status);
        $query = $this->db->get();

        $total = 0;
        foreach ($query->result() as $row) {
            $total += $row->amount ?? 0;
        }

        return $total;
    }

    /**
     * Get total count of all online payments
     *
     * @return int Total count of all online payments
     */
    public function get_total_online_payments_count()
    {
        return $this->db->count_all_results('online_payments');
    }

    /**
     * Get count of home banners
     *
     * @return int Count of home banners
     */
    public function get_home_banners_count()
    {
        return $this->db->count_all('images');
    }

    /**
     * Get count of FAQs
     *
     * @return int Count of FAQs
     */
    public function get_faqs_count()
    {
        return $this->db->count_all('faqs');
    }

    /**
     * Get count of testimonials
     *
     * @return int Count of testimonials
     */
    public function get_testimonials_count()
    {
        return $this->db->count_all('video_testimonials');
    }

    /**
     * Get count of portfolio projects
     *
     * @return int Count of portfolio projects
     */
    public function get_portfolio_projects_count()
    {
        return $this->db->count_all('portfolio_projects');
    }

    /**
     * Get the last 5 projects with their payment progress
     *
     * @return array Array of projects with payment progress
     */
    public function get_projects_payment_progress()
    {
        $projects = [];

        // Get the last 5 projects
        $this->db->select('po.id, po.project_name, po.project_price');
        $this->db->from('project_orders po');
        $this->db->order_by('po.id', 'DESC');
        $this->db->limit(5);
        $query = $this->db->get();
        $project_data = $query->result_array();

        foreach ($project_data as $project) {
            // Get total amount paid for this project
            $this->db->select_sum('amount');
            $this->db->from('payment_periods');
            $this->db->where('project_order_id', $project['id']);
            $this->db->where('payment_status', 'success');
            $query = $this->db->get();
            $total_paid = $query->row()->amount ?? 0;

            // Calculate percentage
            $percentage = 0;
            if ($project['project_price'] > 0) {
                $percentage = round(($total_paid / $project['project_price']) * 100);
            }

            // Ensure percentage doesn't exceed 100%
            $percentage = min($percentage, 100);

            // Get payment status
            $this->db->select('COUNT(*) as total_payments, SUM(CASE WHEN payment_status = "success" THEN 1 ELSE 0 END) as success_payments');
            $this->db->from('payment_periods');
            $this->db->where('project_order_id', $project['id']);
            $query = $this->db->get();
            $payment_status = $query->row_array();

            $all_payments_success = false;
            if ($payment_status['total_payments'] > 0 && $payment_status['total_payments'] == $payment_status['success_payments']) {
                $all_payments_success = true;
            }

            $projects[] = [
                'id' => $project['id'],
                'project_name' => $project['project_name'],
                'percentage' => $percentage,
                'all_payments_success' => $all_payments_success
            ];
        }

        return $projects;
    }

    /**
     * Get user registration counts by month for the current year
     *
     * @return array Array of user registration counts by month
     */
    public function get_user_registrations_by_month()
    {
        $current_year = date('Y');

        // Initialize array with all months set to 0
        $months = [
            'Jan' => 0, 'Feb' => 0, 'Mar' => 0, 'Apr' => 0,
            'May' => 0, 'Jun' => 0, 'Jul' => 0, 'Aug' => 0,
            'Sep' => 0, 'Oct' => 0, 'Nov' => 0, 'Dec' => 0
        ];

        // Query to get registration counts by month for the current year
        $this->db->select("MONTHNAME(created_at) as month, COUNT(*) as count");
        $this->db->from('users');
        $this->db->where("YEAR(created_at) = ", $current_year);
        $this->db->group_by("MONTH(created_at)");
        $this->db->order_by("MONTH(created_at)", "ASC");
        $query = $this->db->get();

        // Fill the array with actual counts
        foreach ($query->result() as $row) {
            $month_abbr = substr($row->month, 0, 3);
            $months[$month_abbr] = (int)$row->count;
        }

        return $months;
    }

    /**
     * Get revenue by month for the current year
     *
     * @return array Array of revenue amounts by month
     */
    public function get_revenue_by_month()
    {
        $current_year = date('Y');

        // Initialize array with all months set to 0
        $months = [
            'Jan' => 0, 'Feb' => 0, 'Mar' => 0, 'Apr' => 0,
            'May' => 0, 'Jun' => 0, 'Jul' => 0, 'Aug' => 0,
            'Sep' => 0, 'Oct' => 0, 'Nov' => 0, 'Dec' => 0
        ];

        // Query to get revenue by month for the current year
        $this->db->select("MONTHNAME(last_payment_date) as month, SUM(amount) as total");
        $this->db->from('payment_periods');
        $this->db->where('payment_status', 'success');
        $this->db->where("YEAR(last_payment_date) = ", $current_year);
        $this->db->group_by("MONTH(last_payment_date)");
        $this->db->order_by("MONTH(last_payment_date)", "ASC");
        $query = $this->db->get();

        // Fill the array with actual revenue
        foreach ($query->result() as $row) {
            $month_abbr = substr($row->month, 0, 3);
            $months[$month_abbr] = (float)$row->total;
        }

        return $months;
    }

    /**
     * Get project status distribution
     *
     * @return array Array of project counts by status
     */
    public function get_project_status_distribution()
    {
        $statuses = ['active', 'success', 'hold'];
        $result = [];

        foreach ($statuses as $status) {
            $this->db->where('project_status', $status);
            $count = $this->db->count_all_results('project_orders');
            $result[$status] = $count;
        }

        return $result;
    }

    /**
     * Get website content distribution
     *
     * @return array Array of content counts by type
     */
    public function get_website_content_distribution()
    {
        $result = [
            'Home Banners' => $this->get_home_banners_count(),
            'FAQs' => $this->get_faqs_count(),
            'Testimonials' => $this->get_testimonials_count(),
            'Portfolio Projects' => $this->get_portfolio_projects_count()
        ];

        return $result;
    }

    /**
     * Get combined monthly data for revenue and user registrations
     *
     * @return array Array with revenue and registration data by month
     */
    public function get_monthly_revenue_and_registrations()
    {
        $revenue_data = $this->get_revenue_by_month();
        $registration_data = $this->get_user_registrations_by_month();

        return [
            'months' => array_keys($revenue_data),
            'revenue' => array_values($revenue_data),
            'registrations' => array_values($registration_data)
        ];
    }

    /**
     * Get message activity data by month
     *
     * @return array Array with message counts by month
     */
    public function get_message_activity_by_month()
    {
        $current_year = date('Y');

        // Initialize array with all months set to 0
        $months = [
            'Jan' => 0, 'Feb' => 0, 'Mar' => 0, 'Apr' => 0,
            'May' => 0, 'Jun' => 0, 'Jul' => 0, 'Aug' => 0,
            'Sep' => 0, 'Oct' => 0, 'Nov' => 0, 'Dec' => 0
        ];

        // Query to get message counts by month for the current year
        $this->db->select("MONTHNAME(created_at) as month, COUNT(*) as count");
        $this->db->from('messages');
        $this->db->where("YEAR(created_at) = ", $current_year);
        $this->db->group_by("MONTH(created_at)");
        $this->db->order_by("MONTH(created_at)", "ASC");
        $query = $this->db->get();

        // Fill the array with actual counts
        foreach ($query->result() as $row) {
            $month_abbr = substr($row->month, 0, 3);
            $months[$month_abbr] = (int)$row->count;
        }

        return $months;
    }

    /**
     * Get user registration distribution by month
     *
     * @return array Array with user registration counts by month
     */
    public function get_user_registration_distribution()
    {
        $current_year = date('Y');

        // Query to get user registration counts by month for the current year
        $this->db->select("MONTHNAME(created_at) as month, COUNT(*) as count");
        $this->db->from('users');
        $this->db->where("YEAR(created_at) = ", $current_year);
        $this->db->group_by("MONTH(created_at)");
        $this->db->order_by("MONTH(created_at)", "ASC");
        $query = $this->db->get();

        $result = [];

        // Fill the array with actual counts
        foreach ($query->result() as $row) {
            $result[$row->month] = (int)$row->count;
        }

        return $result;
    }

    /**
     * Get new user registrations in the last 24 hours
     *
     * @return array Array of new users registered in last 24 hours
     */
    public function get_new_user_registrations_24h()
    {
        $this->db->select('id, first_name, last_name, email, username, created_at');
        $this->db->from('users');
        $this->db->where('created_at >=', date('Y-m-d H:i:s', strtotime('-24 hours')));
        $this->db->order_by('created_at', 'DESC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get new product orders in the last 24 hours
     *
     * @return array Array of new product orders in last 24 hours
     */
    public function get_new_product_orders_24h()
    {
        $this->db->select('po.id, po.order_number, po.product_title, po.price, po.created_at, u.first_name, u.last_name, u.email');
        $this->db->from('product_orders po');
        $this->db->join('users u', 'po.user_id = u.id', 'left');
        $this->db->where('po.created_at >=', date('Y-m-d H:i:s', strtotime('-24 hours')));
        $this->db->order_by('po.created_at', 'DESC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get payment method distribution
     *
     * @return array Array with payment method counts
     */
    public function get_payment_method_distribution()
    {
        // Query to get payment method counts
        $this->db->select("mode_of_payment, COUNT(*) as count");
        $this->db->from('project_orders');
        $this->db->group_by("mode_of_payment");
        $query = $this->db->get();

        $result = [];

        // Fill the array with actual counts
        foreach ($query->result() as $row) {
            $payment_method = !empty($row->mode_of_payment) ? $row->mode_of_payment : 'Not Specified';
            $result[$payment_method] = (int)$row->count;
        }

        return $result;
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
}
