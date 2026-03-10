<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Cron_model extends CI_Model {

    public function __construct() {
        parent::__construct();
        $this->load->database();
    }

    /**
     * Save cron job log
     *
     * @param string $log_content Log content
     * @return bool Success status
     */
    public function save_cron_log($log_content) {
        $data = [
            'log_content' => $log_content
        ];

        return $this->db->insert('cron_logs', $data);
    }

    /**
     * Get the latest cron log
     *
     * @return string Latest log content
     */
    public function get_latest_log() {
        $this->db->order_by('id', 'DESC');
        $this->db->limit(1);
        $query = $this->db->get('cron_logs');

        if ($query->num_rows() > 0) {
            return $query->row()->log_content;
        }

        return "No logs found.";
    }

    /**
     * Get the latest cron log timestamp
     *
     * @return string|null Latest log created_at timestamp or null if no logs found
     */
    public function get_latest_log_time() {
        $this->db->select('created_at');
        $this->db->order_by('id', 'DESC');
        $this->db->limit(1);
        $query = $this->db->get('cron_logs');

        if ($query->num_rows() > 0) {
            return $query->row()->created_at;
        }

        return null;
    }

    /**
     * Get recent cron logs
     *
     * @param int $limit Number of logs to retrieve
     * @return array Recent logs
     */
    public function get_recent_logs($limit = 5) {
        $this->db->order_by('id', 'DESC');
        $this->db->limit($limit);
        $query = $this->db->get('cron_logs');

        return $query->result_array();
    }

    /**
     * Get a specific log by ID
     *
     * @param int $log_id Log ID
     * @return array|null Log data or null if not found
     */
    public function get_log_by_id($log_id) {
        $this->db->where('id', $log_id);
        $query = $this->db->get('cron_logs');

        if ($query->num_rows() > 0) {
            return $query->row_array();
        }

        return null;
    }

    /**
     * Delete a log by ID
     *
     * @param int $log_id Log ID
     * @return bool Success status
     */
    public function delete_log($log_id) {
        $this->db->where('id', $log_id);
        return $this->db->delete('cron_logs');
    }

    /**
     * Get the last run time for a specific job
     *
     * @param string $job_name Name of the job
     * @return string|null Last run time or null if never run
     */
    public function get_last_run_time($job_name) {
        $this->db->select('created_at');
        $this->db->like('log_content', "Running {$job_name} job");
        $this->db->order_by('created_at', 'DESC');
        $this->db->limit(1);
        $query = $this->db->get('cron_logs');

        if ($query->num_rows() > 0) {
            return $query->row()->created_at;
        }

        return null;
    }

    /**
     * Update job status (placeholder method for compatibility)
     * Since we're using log-based tracking, this method doesn't need to do anything
     * but exists to prevent errors when called from the controller
     *
     * @param string $job_name Name of the job
     * @param bool $status Job execution status
     * @return bool Always returns true
     */
    public function update_job_status($job_name, $status) {
        // This method is called from the controller but since we're using
        // log-based tracking through save_cron_log(), we don't need to
        // maintain a separate job status table
        return true;
    }

    /**
     * Get logs by date range
     *
     * @param string $date_from Start date (Y-m-d format)
     * @param string $date_to End date (Y-m-d format)
     * @return array Logs within the date range
     */
    public function get_logs_by_date_range($date_from, $date_to) {
        $this->db->where('DATE(created_at) >=', $date_from);
        $this->db->where('DATE(created_at) <=', $date_to);
        $this->db->order_by('id', 'DESC');
        $query = $this->db->get('cron_logs');

        return $query->result_array();
    }

    /**
     * Get all logs
     *
     * @return array All logs
     */
    public function get_all_logs() {
        $this->db->order_by('id', 'DESC');
        $query = $this->db->get('cron_logs');

        return $query->result_array();
    }

    /**
     * Bulk delete logs by IDs
     *
     * @param array $log_ids Array of log IDs to delete
     * @return int Number of deleted logs
     */
    public function bulk_delete_logs($log_ids) {
        if (empty($log_ids) || !is_array($log_ids)) {
            return 0;
        }

        // Sanitize the IDs to ensure they are integers
        $sanitized_ids = array_map('intval', $log_ids);
        $sanitized_ids = array_filter($sanitized_ids, function($id) {
            return $id > 0;
        });

        if (empty($sanitized_ids)) {
            return 0;
        }

        $this->db->where_in('id', $sanitized_ids);
        $this->db->delete('cron_logs');

        return $this->db->affected_rows();
    }

    /**
     * Get logs count by date range
     *
     * @param string $date_from Start date (Y-m-d format)
     * @param string $date_to End date (Y-m-d format)
     * @return int Number of logs in the date range
     */
    public function get_logs_count_by_date_range($date_from, $date_to) {
        $this->db->where('DATE(created_at) >=', $date_from);
        $this->db->where('DATE(created_at) <=', $date_to);
        return $this->db->count_all_results('cron_logs');
    }

    /**
     * Get total logs count
     *
     * @return int Total number of logs
     */
    public function get_total_logs_count() {
        return $this->db->count_all('cron_logs');
    }

    /**
     * Delete all logs
     *
     * @return int Number of deleted logs
     */
    public function delete_all_logs() {
        // Get count before deletion
        $count = $this->db->count_all('cron_logs');

        // Delete all logs
        $this->db->empty_table('cron_logs');

        return $count;
    }

}


