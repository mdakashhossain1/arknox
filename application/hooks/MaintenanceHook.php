<?php
defined('BASEPATH') or exit('No direct script access allowed');

class MaintenanceHook
{
    public function check_maintenance_mode()
    {
        // Get CodeIgniter instance
        $CI =& get_instance();

        // Load necessary libraries and models
        $CI->load->database();
        $CI->load->library('session');

        // Check if maintenance settings exist in database
        $query = $CI->db->get_where('settings', array('key' => 'maintenance_settings'));

        if ($query->num_rows() > 0) {
            $maintenance_settings = json_decode($query->row()->value, true);
        } else {
            // Default settings if not found
            $maintenance_settings = array(
                'is_active' => false,
                'title' => 'Site Under Maintenance',
                'message' => 'Our website is currently undergoing maintenance. Please check back later.'
            );
        }

        // Check if maintenance mode is active
        if (isset($maintenance_settings['is_active']) && $maintenance_settings['is_active']) {
            // Allow admin access - check if user is logged in as admin
            $logged_in = $CI->session->userdata('logged_in');
            $user_role = $CI->session->userdata('user_role');

            if ($logged_in && $user_role == 'admin') {
                return; // Allow admin to access the site
            }

            // Check if current request is for admin login page or admin area
            $current_uri = $_SERVER['REQUEST_URI'];
            if (strpos($current_uri, 'login') !== false ||
                strpos($current_uri, 'admin') !== false ||
                strpos($current_uri, 'Login') !== false) {
                return; // Allow access to login page and admin area
            }

            // Show maintenance page for all other users
            $data = array(
                'title' => isset($maintenance_settings['title']) ? $maintenance_settings['title'] : 'Site Under Maintenance',
                'message' => isset($maintenance_settings['message']) ? $maintenance_settings['message'] : 'Our website is currently undergoing maintenance. Please check back later.'
            );

            // Set HTTP 503 status
            http_response_code(503);

            // Load maintenance view directly
            include APPPATH . 'views/maintenance.php';
            exit;
        }
    }
}
