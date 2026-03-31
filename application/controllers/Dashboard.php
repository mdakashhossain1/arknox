<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Dashboard extends CI_Controller
{

    public function __construct()
    {
        parent::__construct();
        // Load the necessary libraries and helpers
        $this->load->library('session');
        $this->load->database();
        $this->load->model('User_model');
        $this->load->model('Store_model');
        $this->load->helper('mail'); // Load mail helper for ordinal_suffix function
        $this->load->helper('date'); // Load date helper for timespan function
        $this->load->helper('layout'); // Load layout helper for master layout

        // Ensure the user is logged in
        if (!$this->session->userdata('logged_in')) {
            redirect('login');
        }
    }

    /**
     * Render view with master layout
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
            $data['title'] = 'Dashboard | ARknox';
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

    /**
     * Render admin view with admin master layout
     *
     * @param string $view The view file to render
     * @param array $data Data to pass to the view
     * @return void
     */
    private function _render_admin($view, $data = array())
    {
        // Ensure title is set
        if (!isset($data['title'])) {
            $data['title'] = 'Admin Dashboard | ARknox';
        }

        // Clear previous content sections
        clear_sections();

        // Load the view content and capture it
        $content = $this->load->view($view, $data, true);

        // Prepare layout data
        $layout_data = array_merge($data, array(
            'content'        => get_content() ?: $content,
            'additional_css' => get_css(),
            'additional_js'  => get_js(),
        ));

        // Render admin master layout
        $this->load->view('admin/master_layout', $layout_data);
    }

    /**
     * Check if today is the user's birthday
     *
     * @param string $dob Date of birth in Y-m-d format
     * @return array|bool Birthday data or false if not birthday
     */
    private function _check_birthday($dob)
    {
        if (empty($dob)) {
            return false;
        }

        // Get current month and day
        $today_month_day = date('m-d');

        // Get month and day from date of birth
        $birth_month_day = date('m-d', strtotime($dob));

        // Check if today is the user's birthday
        if ($today_month_day === $birth_month_day) {
            // Calculate age
            $birth_date = new DateTime($dob);
            $today = new DateTime();
            $age = $today->diff($birth_date)->y;

            return [
                'is_birthday' => true,
                'age' => $age,
                'age_suffix' => ordinal_suffix($age)
            ];
        }

        return false;
    }

    // Admin dashboard method
    public function admin_dashboard()
    {
        $this->_check_user_role('admin'); // Check if the user is admin

        // Fetch total users
        $data['total_users'] = $this->User_model->get_user_count();
        $data['total_messages'] = $this->User_model->get_messages_count();

        // Load cron job status
        $this->load->model('Cron_model');
        $data['latest_cron_log'] = $this->Cron_model->get_latest_log();
        $data['recent_logs'] = $this->Cron_model->get_recent_logs(5);

        // Check if cron has run in the last 24 hours
        $latest_log_time = $this->Cron_model->get_latest_log_time();
        $data['cron_warning'] = false;
        if (empty($latest_log_time) || strtotime($latest_log_time) < strtotime('-24 hours')) {
            $data['cron_warning'] = true;
        }

        // Load Admin model and get total revenue and payments data
        $this->load->model('Admin_model');
        $data['total_revenue'] = $this->Admin_model->get_total_revenue();
        $data['total_pending_count'] = $this->Admin_model->get_total_pending_payments_count();
        $data['total_pending_amount'] = $this->Admin_model->get_total_pending_payments_amount();
        $data['total_success_count'] = $this->Admin_model->get_total_success_payments_count();

        // Get project counts by status
        $data['active_projects_count'] = $this->Admin_model->get_active_projects_count();
        $data['completed_projects_count'] = $this->Admin_model->get_completed_projects_count();
        $data['hold_projects_count'] = $this->Admin_model->get_hold_projects_count();

        // Get offline payment statistics
        $data['offline_pending_count'] = $this->Admin_model->get_offline_payments_count('pending');
        $data['offline_success_count'] = $this->Admin_model->get_offline_payments_count('success');
        $data['offline_rejected_count'] = $this->Admin_model->get_offline_payments_count('rejected');
        $data['offline_pending_amount'] = $this->Admin_model->get_offline_payments_amount('pending');
        $data['offline_success_amount'] = $this->Admin_model->get_offline_payments_amount('success');
        $data['offline_rejected_amount'] = $this->Admin_model->get_offline_payments_amount('rejected');

        // Get online payment statistics
        $data['online_pending_count'] = $this->Admin_model->get_online_payments_count('pending');
        $data['online_success_count'] = $this->Admin_model->get_online_payments_count('success');
        $data['online_failed_count'] = $this->Admin_model->get_online_payments_count('failed');
        $data['online_success_amount'] = $this->Admin_model->get_online_payments_amount('success');
        $data['total_online_count'] = $this->Admin_model->get_total_online_payments_count();

        // Calculate total offline payments count for pie chart
        $data['total_offline_count'] = $data['offline_pending_count'] + $data['offline_success_count'] + $data['offline_rejected_count'];

        // Get website content statistics
        $data['home_banners_count'] = $this->Admin_model->get_home_banners_count();
        $data['faqs_count'] = $this->Admin_model->get_faqs_count();
        $data['testimonials_count'] = $this->Admin_model->get_testimonials_count();
        $data['portfolio_projects_count'] = $this->Admin_model->get_portfolio_projects_count();

        // Get user registration data by month for chart
        $data['user_registrations_by_month'] = $this->Admin_model->get_user_registrations_by_month();

        // Get revenue data by month for chart
        $data['revenue_by_month'] = $this->Admin_model->get_revenue_by_month();

        // Get project payment progress data
        $data['project_payment_progress'] = $this->Admin_model->get_projects_payment_progress();

        // Get data for new charts
        $data['project_status_distribution'] = $this->Admin_model->get_project_status_distribution();
        $data['website_content_distribution'] = $this->Admin_model->get_website_content_distribution();
        $data['monthly_revenue_and_registrations'] = $this->Admin_model->get_monthly_revenue_and_registrations();

        // Get data for additional charts
        $data['message_activity'] = $this->Admin_model->get_message_activity_by_month();
        $data['user_registration_distribution'] = $this->Admin_model->get_user_registration_distribution();
        $data['payment_method_distribution'] = $this->Admin_model->get_payment_method_distribution();

        $data['title'] = 'Admin Dashboard';
        $this->_render_admin('admin/dashboard', $data);
    }

    // User dashboard method
    public function user_dashboard()
    {
        $this->_check_user_role('user'); // Check if the user is a standard user

        // Initialize data array
        $data = [];

        // Get current user ID from session (try both for compatibility)
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Check profile completion for KYC requirements
        $profile_completion = $this->User_model->check_profile_completion($user_id);
        $data['profile_completion'] = $profile_completion;

        // Get user details including date of birth
        $user_details = $this->User_model->getUserById($user_id);

        // Check if today is the user's birthday
        $birthday_data = $this->_check_birthday($user_details['dob'] ?? null);

        // If it's the user's birthday, add birthday data to the view
        if ($birthday_data) {
            $data['birthday'] = $birthday_data;
            $data['user_name'] = $user_details['first_name'] ?? 'User';
        }

        // Get total projects for this user
        $data['total_projects'] = $this->User_model->count_user_projects($user_id);

        // Get payment progress
        $data['payment_progress'] = $this->User_model->get_payment_progress($user_id);

        // Get pending payments
        $data['pending_payments'] = $this->User_model->get_pending_payments($user_id);

        // Get completed projects
        $data['completed_projects'] = $this->User_model->count_completed_projects($user_id);

        $data['project_status_pending_payments'] = $this->User_model->get_project_status_pending_payments($user_id);

        // Get payment progress per project
        $data['project_progress'] = $this->User_model->get_payment_progress_per_project($user_id);

        // get pychart paymnet details
        $data['payment_pychart_progress'] = $this->User_model->get_payment_pychart_progress($user_id);

        // Get user-specific payment timeline for chart
        $data['user_payment_timeline'] = $this->User_model->get_user_payment_timeline($user_id);

        // Get user project status distribution for pie chart
        $data['user_project_status'] = $this->User_model->get_user_project_status_distribution($user_id);



        $data['title'] = 'User Dashboard';
        $this->_render('users/dashboard', $data);
    }

    // Private method to check user roles
    private function _check_user_role($role)
    {
        if ($this->session->userdata('user_role') !== $role) {
            // Set flash message and redirect to login if role doesn't match
            $this->session->set_flashdata('error', 'Access denied. Insufficient permissions.');
            redirect('login');
        }
    }

    /**
     * Generate and download payment history report
     */
    public function generate_payment_report()
    {
        $this->_check_user_role('user'); // Ensure only users can access this

        // Get current user ID from session (try both for compatibility)
        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Load required libraries and models
        $this->load->dbutil();
        $this->load->helper('file');
        $this->load->helper('download');

        // Get payment history data
        $payment_history = $this->User_model->get_user_payment_history($user_id);

        if (empty($payment_history)) {
            $this->session->set_flashdata('error', 'No payment history found.');
            redirect('dashboard/user_dashboard');
            return;
        }

        // Convert the data to a CSV string
        $query = $this->db->query("SELECT
            po.project_name as 'Project Name',
            pp.label as 'Payment Label',
            pp.payment_date as 'Payment Due Date',
            pp.last_payment_date as 'Last Payment Date',
            pp.payment_status as 'Payment Status',
            pp.amount as 'Amount',
            pp.currency as 'Currency'
            FROM payment_periods pp
            LEFT JOIN project_orders po ON pp.project_order_id = po.id
            WHERE pp.user_id = ?
            ORDER BY pp.payment_date DESC", [$user_id]);

        $csv = $this->dbutil->csv_from_result($query);

        // Generate a filename with timestamp
        $filename = 'payment_history_' . date('Y-m-d_H-i-s') . '.csv';

        // Force download the CSV file
        force_download($filename, $csv);
    }

    /**
     * Display user's purchased products
     */
    public function purchased_products()
    {
        $this->_check_user_role('user'); // Ensure only users can access this

        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        $data['title'] = 'My Purchased Products';
        $data['purchased_products'] = $this->Store_model->get_user_orders($user_id);

        $this->_render('users/purchased_products', $data);
    }

    /**
     * Display product download page
     */
    public function download_product($order_id)
    {
        $this->_check_user_role('user'); // Ensure only users can access this

        $user_id = $this->session->userdata('user_id') ?: $this->session->userdata('id');

        // Get order details
        $order = $this->Store_model->get_order_by_id($order_id);

        if (!$order || $order['user_id'] != $user_id || $order['payment_status'] != 'completed') {
            $this->session->set_flashdata('error', 'Access denied or order not found.');
            redirect('users/purchased-products');
        }

        // Check if download access has expired
        if ($order['download_expires_at'] && strtotime($order['download_expires_at']) < time()) {
            $this->session->set_flashdata('error', 'Download access has expired.');
            redirect('users/purchased-products');
        }

        $data['title'] = 'Download Product';
        $data['order'] = $order;
        $data['product_files'] = $this->Store_model->get_product_files_enhanced($order['product_id']);
        $data['download_history'] = $this->Store_model->get_download_history($user_id, $order['product_id']);

        $this->_render('users/download_product', $data);
    }
}

