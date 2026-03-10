<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * TimezoneHook
 *
 * Sets the MySQL timezone to Asia/Kolkata (+05:30) to match PHP timezone
 * This ensures consistency between PHP and MySQL date/time operations
 */
class TimezoneHook
{
    public function set_timezone()
    {
        // Get CodeIgniter instance
        $CI =& get_instance();

        // Check if CodeIgniter instance is available
        if (!$CI) {
            return;
        }

        // Load database if not already loaded
        if (!isset($CI->db)) {
            $CI->load->database();
        }

        // Check if database connection is established
        if ($CI->db && $CI->db->conn_id) {
            try {
                // Set MySQL timezone to Asia/Kolkata (UTC+05:30)
                // This matches the PHP timezone set in index.php
                $CI->db->query("SET time_zone = '+05:30'");
            } catch (Exception $e) {
                // Silently fail if timezone cannot be set
                log_message('error', 'Failed to set MySQL timezone: ' . $e->getMessage());
            }
        }
    }
}
