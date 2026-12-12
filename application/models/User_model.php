<?php
defined('BASEPATH') or exit('No direct script access allowed');

class User_model extends CI_Model
{

    public function is_user_exists($field, $value)
    {
        return $this->db->where($field, $value)->get('users')->num_rows() > 0;
    }

    public function insert_user($data)
    {
        if ($this->db->insert('users', $data)) {
            return true;
        } else {
            // Log the database error message
            log_message('error', 'Insert Error: ' . $this->db->error()['message']);
            return false;
        }
    }

    public function validate_user($email, $password)
    {
        // First, check if the credentials match an admin
        $this->db->where('email', $email);
        $admin_query = $this->db->get('admins');

        if ($admin_query->num_rows() == 1) {
            $admin = $admin_query->row_array();

            // Verify the admin's hashed password
            if (password_verify($password, $admin['password'])) {
                $admin['is_admin'] = true;  // Add an admin flag to the returned data
                return $admin;  // Return admin data if password matches
            }
        }

        // If no match is found in admins, check the users table
        $this->db->where('email', $email);
        $user_query = $this->db->get('users');

        if ($user_query->num_rows() == 1) {
            $user = $user_query->row_array();

            // Verify the user's hashed password
            if (password_verify($password, $user['password'])) {
                $user['is_admin'] = false;  // Add a regular user flag
                return $user;  // Return user data if password matches
            }
        }

        return false;  // No match found in either table
    }


    // ------------ google login ----------------//
    public function check_google_user($data)
    {
        $this->db->where('oauth_uid', $data['oauth_uid']);
        $query = $this->db->get('users');

        if ($query->num_rows() > 0) {
            $this->db->where('oauth_uid', $data['oauth_uid']);
            $this->db->update('users', $data);
            return $query->row_array();
        } else {
            $this->db->insert('users', $data);
            return $this->db->get_where('users', ['oauth_uid' => $data['oauth_uid']])->row_array();
        }
    }



    public function get_all_users()
    {
        $query = $this->db->get('users');
        return $query->result();
    }

    // -------- get only the user messages --------------------//
    public function get_user_messages($username)
    {
        $this->db->where('username', $username); // Filter by username
        $query = $this->db->get('messages');
        return $query->result_array();
    }

    public function get_all_messages()
    {
        $query = $this->db->get('messages');
        return $query->result_array();
    }


    // Function to save the message to the database
    public function save_message($data)
    {
        if ($this->db->insert('messages', $data)) {
            return true;
        } else {
            $error = $this->db->error();
            log_message('error', 'Database Insert Error: ' . $error['message']);
            return false;
        }
    }


    //---------- delete the messages --------------------------------//
    public function delete_message($id)
    {
        $this->db->where('id', $id);
        if ($this->db->delete('messages')) {
            return true;
        } else {
            log_message('error', 'Failed to delete message with ID: ' . $id);
            return false;
        }
    }


    //----------------- update the status ---------------------------//
    public function update_message_status($id, $status, $reply = null)
    {
        $data = ['status' => $status];

        // Only add reply if it's provided
        if ($reply !== null) {
            $data['reply'] = $reply;
        }

        $this->db->where('id', $id);
        return $this->db->update('messages', $data);
    }


    //----------- get un read messages -----------//
    public function get_unread_messages()
    {
        $this->db->where('status', 'unread');
        $this->db->order_by('created_at', 'DESC');
        $this->db->limit(5);
        $query = $this->db->get('messages');
        return $query->result_array();
    }



    // --------------- get new messages ---------------//
    public function get_messages_from_last_day()
    {
        // Assuming `created_at` is the datetime field for each message
        $this->db->where('created_at >=', date('Y-m-d H:i:s', strtotime('-1 day')));
        $query = $this->db->get('messages'); // Replace 'messages' with your table name
        return $query->result();
    }
    // ------------- get the unread messages --------------------------------//
    public function get_unseen_messages()
    {
        $this->db->where('status', 'unread');
        $query = $this->db->get('messages');
        return $query->result_array();
    }

    // ------------- get the read messages --------------------------------//
    public function get_seen_messages()
    {
        $this->db->where('status', 'read');
        $query = $this->db->get('messages');
        return $query->result_array();
    }

    // -------------- get the user messages --------------------------------//
    public function get_user_messages_send_by_admin($username)
    {
        $this->db->where('username', $username);
        $query = $this->db->get('admin_messages');
        return $query->result_array();
    }

    // --------------- get the perticular users --------------------------------//
    public function getUserByEmail($email)
    {
        $query = $this->db->get_where('users', ['email' => $email]);
        return $query->row_array();
    }

    // -------------- upate the user details ---------------------//
    public function update_user_details($email, $data)
    {
        // Get user data before update to check profile completion status
        $user_before = $this->getUserByEmail($email);
        $was_complete_before = false;

        if ($user_before) {
            $completion_before = $this->check_profile_completion($user_before['id']);
            $was_complete_before = $completion_before['is_complete'];
        }

        // Update user details
        $this->db->where('email', $email);
        $update_result = $this->db->update('users', $data);

        // Check if profile is now complete after update
        if ($update_result && $user_before && !$was_complete_before) {
            $user_after = $this->getUserByEmail($email);
            if ($user_after) {
                $completion_after = $this->check_profile_completion($user_after['id']);

                // If profile just became complete, send admin notification
                if ($completion_after['is_complete']) {
                    $this->send_profile_completion_notification($user_after['id']);
                }
            }
        }

        return $update_result;
    }



    //----------------- update the user password-------------------------------//
    public function update_password($email, $hashed_password) {
        if (empty($email) || empty($hashed_password)) {
            return false;
        }

        $this->db->where('email', $email);
        return $this->db->update('users', ['password' => $hashed_password]);
    }

    //----------------- verify current password-------------------------------//
    public function verify_current_password($email, $current_password) {
        if (empty($email) || empty($current_password)) {
            return false;
        }

        $this->db->where('email', $email);
        $query = $this->db->get('users');

        if ($query->num_rows() == 1) {
            $user = $query->row_array();
            return password_verify($current_password, $user['password']);
        }

        return false;
    }

    //----------------- update the user profile -----------------------------------//

    /**
     * Update user profile picture
     * @param string $email User email
     * @param string $profile_picture Profile picture filename
     * @return bool Success status
     */
    public function update_profile_picture($email, $profile_picture)
    {
        if (empty($email)) {
            return false;
        }

        $this->db->where('email', $email);
        return $this->db->update('users', ['profile_picture' => $profile_picture]);
    }

    /**
     * Remove user profile picture
     * @param string $email User email
     * @return bool Success status
     */
    public function remove_profile_picture($email)
    {
        if (empty($email)) {
            return false;
        }

        $this->db->where('email', $email);
        return $this->db->update('users', ['profile_picture' => null]);
    }

    /// ------------------------ get use by id -------------------------------//
    public function getUserById($id)
    {
        // Select specific columns from the users table
        $this->db->select('id, first_name, last_name, email, address, phone, dob');
        $this->db->from('users');
        $this->db->where('id', $id);

        // Execute the query
        $query = $this->db->get();

        // Check if a result was found
        if ($query->num_rows() > 0) {
            return $query->row_array();
        }

        return null;
    }

    /// ------------------------ get complete user details by id for admin -------------------------------//
    public function get_user_by_id_full($id)
    {
        $this->db->where('id', $id);
        $query = $this->db->get('users');

        if ($query->num_rows() > 0) {
            return $query->row_array();
        }

        return null;
    }

    /// ------------------------ update user by id for admin -------------------------------//
    public function update_user_by_id($id, $data)
    {
        $this->db->where('id', $id);
        return $this->db->update('users', $data);
    }

    /// ------------------------ delete user by id for admin -------------------------------//
    public function delete_user_by_id($id)
    {
        // First get user data to delete associated files
        $user = $this->get_user_by_id_full($id);

        if ($user) {
            // Delete profile picture if exists
            if (!empty($user['profile_picture'])) {
                $profile_path = './uploads/profile_pictures/' . $user['profile_picture'];
                if (file_exists($profile_path)) {
                    unlink($profile_path);
                }
            }

            // Delete KYC document if exists
            if (!empty($user['kyc_document'])) {
                $kyc_path = './uploads/kyc_documents/' . $user['kyc_document'];
                if (file_exists($kyc_path)) {
                    unlink($kyc_path);
                }
            }

            // Delete user from database
            $this->db->where('id', $id);
            return $this->db->delete('users');
        }

        return false;
    }

    /// ------------------------ delete the user account ------------------------//

    public function get_user_by_email($email)
    {
        return $this->db->get_where('users', ['email' => $email])->row_array();
    }

    /**
     * Check if user profile is complete for KYC requirements
     * @param int $user_id
     * @return array Profile completion status and missing fields
     */
    public function check_profile_completion($user_id)
    {
        $this->db->select('phone, gender, dob, kyc_document');
        $this->db->where('id', $user_id);
        $user = $this->db->get('users')->row_array();

        if (!$user) {
            return [
                'is_complete' => false,
                'missing_fields' => ['user_not_found'],
                'completion_percentage' => 0
            ];
        }

        $required_fields = [
            'phone' => 'Phone Number',
            'gender' => 'Gender',
            'dob' => 'Date of Birth',
            'kyc_document' => 'KYC Document'
        ];

        $missing_fields = [];
        $completed_fields = 0;

        foreach ($required_fields as $field => $label) {
            if (empty($user[$field]) || $user[$field] === null || trim($user[$field]) === '') {
                $missing_fields[] = [
                    'field' => $field,
                    'label' => $label
                ];
            } else {
                $completed_fields++;
            }
        }

        $total_fields = count($required_fields);
        $completion_percentage = ($completed_fields / $total_fields) * 100;
        $is_complete = empty($missing_fields);

        return [
            'is_complete' => $is_complete,
            'missing_fields' => $missing_fields,
            'completion_percentage' => round($completion_percentage, 2),
            'completed_fields' => $completed_fields,
            'total_fields' => $total_fields
        ];
    }

    /**
     * Send profile completion notification to admin
     * @param int $user_id
     * @return bool Success status
     */
    private function send_profile_completion_notification($user_id)
    {
        try {
            // Load required helpers and libraries
            $CI =& get_instance();
            $CI->load->helper('mail');

            // Get complete user details
            $user = $this->get_user_by_id_full($user_id);
            if (!$user) {
                log_message('error', 'User not found for profile completion notification. User ID: ' . $user_id);
                return false;
            }

            // Get all admin emails
            $CI->db->select('email');
            $CI->db->from('admins');
            $admin_query = $CI->db->get();

            if ($admin_query->num_rows() == 0) {
                log_message('error', 'No admin email found for profile completion notification');
                return false;
            }

            $admin_emails = array_column($admin_query->result_array(), 'email');
            $primary_admin_email = $admin_emails[0]; // Send to first admin as primary recipient
            $cc_emails = array_slice($admin_emails, 1); // Other admins as CC

            // Prepare email data
            $data = [
                'user_id' => $user['id'],
                'first_name' => $user['first_name'],
                'last_name' => $user['last_name'],
                'username' => $user['username'],
                'email' => $user['email'],
                'phone' => $user['phone'],
                'gender' => $user['gender'],
                'dob' => $user['dob'],
                'citizenship' => $user['citizenship'],
                'address' => $user['address'],
                'alternate_phone' => $user['alternate_phone'],
                'kyc_document' => $user['kyc_document'],
                'profile_picture' => $user['profile_picture'],
                'created_at' => $user['created_at'],
                'completion_date' => date('F j, Y, g:i a'),
                'admin_dashboard_url' => base_url('admin/users'),
                'user_profile_url' => base_url('admin/view_user/' . $user['id'])
            ];

            // Send email notification to admin(s)
            $result = send_template_mail(
                $primary_admin_email,
                'New User Profile Completed - ' . $user['first_name'] . ' ' . $user['last_name'],
                'emails/admin_profile_completion_notification',
                $data,
                'ArKnox System',
                [], // No attachments
                $cc_emails // CC other admins
            );

            if ($result) {
                log_message('info', 'Profile completion notification sent to admin for user: ' . $user['email']);
                return true;
            } else {
                log_message('error', 'Failed to send profile completion notification to admin for user: ' . $user['email']);
                return false;
            }

        } catch (Exception $e) {
            log_message('error', 'Exception in send_profile_completion_notification: ' . $e->getMessage());
            return false;
        }
    }

    /**
     * Get user by OAuth UID
     *
     * @param string $oauth_uid OAuth UID
     * @return array|null User data or null if not found
     */
    public function get_user_by_oauth_uid($oauth_uid)
    {
        return $this->db->get_where('users', ['oauth_uid' => $oauth_uid])->row_array();
    }

    public function delete_user_by_email($email)
    {
        return $this->db->delete('users', ['email' => $email]);
    }

    /// ------------------------ get all users count -------------------------//
    public function get_user_count()
    {
        return $this->db->count_all('users');
    }

    //----------------------- get all messages count ---------------------//
    public function get_messages_count()
    {
        $this->db->where('status', 'unread');
        return $this->db->count_all('messages');
    }


    // -------------------------- get user total projects -----------------//
    public function count_user_projects($user_id)
    {
        $this->db->where('user_id', $user_id);
        return $this->db->count_all_results('project_orders');
    }

    ///--------------------- Get total amount due for all projects ------------------///
    public function get_payment_progress($user_id)
    {
        // Get total amount due for all projects
        $this->db->select_sum('project_price');
        $this->db->where('user_id', $user_id);
        $query = $this->db->get('project_orders');
        $total_due = $query->row()->project_price ?? 0;

        // Get total amount paid (payment_status = 'success' means completed payment)
        $this->db->select_sum('amount');
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'success');
        $query = $this->db->get('payment_periods');
        $total_paid = $query->row()->amount ?? 0;

        // Calculate percentage
        if ($total_due > 0) {
            $percentage = round(($total_paid / $total_due) * 100);
        } else {
            $percentage = 0;
        }

        return [
            'percentage' => $percentage,
            'total_paid' => $total_paid,
            'total_due' => $total_due,
            'pending_amount' => $total_due - $total_paid
        ];
    }

    /// -------------------------- get peidng payments ---------------//
    public function get_pending_payments($user_id)
    {
        $this->db->select_sum('amount');
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status !=', 'success');
        $query = $this->db->get('payment_periods');

        return $query->row()->amount ?? 0;
    }

    // ------------------------- user completed project ---------------//
    public function count_completed_projects($user_id)
    {
        $this->db->where('user_id', $user_id);
        $this->db->where('project_status', 'success');
        return $this->db->count_all_results('project_orders');
    }


    /// -------------- get project status using pending payments ------------//
    public function get_project_status_pending_payments($user_id)
    {
        $this->db->select('po.project_name, pp.amount, pp.currency, pp.payment_date');
        $this->db->from('payment_periods pp');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id');
        $this->db->where('pp.user_id', $user_id);
        $this->db->where('pp.payment_status', 'pending');
        return $this->db->get()->result_array();
    }

    //------------------- project progress -------------------------------//
    public function get_payment_progress_per_project($user_id)
    {
        $this->db->select('po.project_name,
                       SUM(CASE WHEN pp.payment_status = "success" THEN pp.amount ELSE 0 END) as paid_amount,
                       SUM(pp.amount) as total_amount,
                       MAX(pp.payment_status) as payment_status');
        $this->db->from('payment_periods pp');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id');
        $this->db->where('pp.user_id', $user_id);
        $this->db->group_by('po.project_name');
        return $this->db->get()->result_array();
    }

    // ------------------- get project completed payment as compared to not paid -----------//
    public function get_payment_pychart_progress($user_id)
    {
        $query = $this->db->query("
        SELECT
            SUM(CASE WHEN payment_status = 'success' THEN amount ELSE 0 END) AS paid_amount,
            SUM(CASE WHEN payment_status != 'success' THEN amount ELSE 0 END) AS pending_amount
        FROM payment_periods
        WHERE user_id = ?
    ", [$user_id]); // Use parameterized query to prevent SQL injection

        return $query->row_array();
    }

    //-------------------- get project data in arch chart ---------------------------//
    public function get_payment_data()
    {
        $this->db->select('payment_date, amount, payment_status');
        $this->db->from('payment_periods');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get user-specific payment timeline data for charts
     * Shows upcoming and past payment dates with amounts
     *
     * @param int $user_id User ID
     * @return array Payment timeline data
     */
    public function get_user_payment_timeline($user_id)
    {
        $this->db->select('pp.payment_date, pp.amount, pp.payment_status, po.project_name, pp.label');
        $this->db->from('payment_periods pp');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id', 'left');
        $this->db->where('pp.user_id', $user_id);
        $this->db->order_by('pp.payment_date', 'ASC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get project completion status for pie chart
     * Shows completed vs in-progress vs pending projects
     *
     * @param int $user_id User ID
     * @return array Project status distribution
     */
    public function get_user_project_status_distribution($user_id)
    {
        $this->db->select('project_status, COUNT(*) as count');
        $this->db->from('project_orders');
        $this->db->where('user_id', $user_id);
        $this->db->group_by('project_status');
        $query = $this->db->get();
        $results = $query->result_array();

        // Initialize counts
        $distribution = [
            'completed' => 0,
            'in_progress' => 0,
            'pending' => 0,
            'hold' => 0
        ];

        // Map database statuses to our categories
        foreach ($results as $result) {
            switch ($result['project_status']) {
                case 'success':
                case 'completed':
                    $distribution['completed'] += $result['count'];
                    break;
                case 'in_progress':
                case 'active':
                    $distribution['in_progress'] += $result['count'];
                    break;
                case 'hold':
                case 'paused':
                    $distribution['hold'] += $result['count'];
                    break;
                default:
                    $distribution['pending'] += $result['count'];
                    break;
            }
        }

        return $distribution;
    }

    /**
     * Get complete payment history for a user
     *
     * @param int $user_id User ID
     * @return array Payment history data
     */
    public function get_user_payment_history($user_id)
    {
        $this->db->select('pp.id, pp.project_order_id, po.project_name, pp.payment_date, pp.last_payment_date,
                          pp.payment_status, pp.amount, pp.currency, pp.label');
        $this->db->from('payment_periods pp');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id', 'left');
        $this->db->where('pp.user_id', $user_id);
        $this->db->order_by('pp.payment_date', 'DESC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get users who have a birthday today
     *
     * @return array Users with birthdays today
     */
    public function get_users_with_birthday_today()
    {
        // Get current month and day
        $today_month_day = date('m-d');

        // Query to find users whose birthday is today
        $this->db->select('id, first_name, last_name, email, dob');
        $this->db->from('users');
        $this->db->where("DATE_FORMAT(dob, '%m-%d') = ", $today_month_day);
        $this->db->where('email IS NOT NULL');
        $this->db->where('email !=', '');

        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get users with pending payments
     *
     * @return array Users with pending payments
     */
    public function get_users_with_pending_payments()
    {
        // Get users who have pending payments
        $this->db->select('DISTINCT(u.id), u.first_name, u.last_name, u.email, u.phone');
        $this->db->from('users u');
        $this->db->join('payment_periods pp', 'u.id = pp.user_id');
        $this->db->where('pp.payment_status', 'pending');
        $this->db->where('u.email IS NOT NULL');
        $this->db->where('u.email !=', '');

        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Get detailed pending payment information for a user
     *
     * @param int $user_id User ID
     * @return array Detailed pending payment information
     */
    public function get_detailed_pending_payments($user_id)
    {
        $this->db->select('pp.id, pp.project_order_id, po.project_name, pp.label, pp.payment_date,
                          pp.amount, pp.currency, pp.payment_status');
        $this->db->from('payment_periods pp');
        $this->db->join('project_orders po', 'pp.project_order_id = po.id', 'left');
        $this->db->where('pp.user_id', $user_id);
        $this->db->where('pp.payment_status', 'pending');
        $this->db->order_by('pp.payment_date', 'ASC');

        $query = $this->db->get();
        return $query->result_array();
    }

    public function get_monitor_api_url($user_id)
    {
        $this->db->select('monitor_api_url');
        $this->db->where('id', $user_id);
        $row = $this->db->get('users')->row_array();
        return $row ? ($row['monitor_api_url'] ?? null) : null;
    }

    public function set_monitor_api_url($user_id, $url)
    {
        $this->db->where('id', $user_id);
        return $this->db->update('users', ['monitor_api_url' => $url ?: null]);
    }

    public function get_monitor_api_secret($user_id)
    {
        $this->db->select('monitor_api_secret');
        $this->db->where('id', $user_id);
        $row = $this->db->get('users')->row_array();
        return $row ? ($row['monitor_api_secret'] ?? null) : null;
    }

    public function set_monitor_api_secret($user_id, $secret)
    {
        $this->db->where('id', $user_id);
        return $this->db->update('users', ['monitor_api_secret' => $secret ?: null]);
    }
}

