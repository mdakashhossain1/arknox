<?php
defined('BASEPATH') or exit('No direct script access allowed');

class ProjectOrderModel extends CI_Model
{
    public function insertProjectOrder($data)
    {
        $this->db->insert('project_orders', $data);
        return $this->db->insert_id();
    }

    public function insertPaymentPeriod($data)
    {
        // Simplified payment period insertion - only store base amount
        // GST calculation will be done automatically during payment processing

        // Remove any GST-related fields that might have been passed
        unset($data['gst_rate']);
        unset($data['base_amount']);
        unset($data['gst_amount']);

        // Insert only the allowed fields
        $this->db->insert('payment_periods', $data);
        return $this->db->insert_id();
    }

    public function get_user_by_username($username)
    {
        return $this->db->get_where('users', ['username' => $username])->row();
    }


    public function getAllProjects()
    {
        $query = $this->db->get('project_orders');
        return $query->result_array();
    }

    public function get_active_projects()
    {
        $this->db->where('project_status', 'active');
        $query = $this->db->get('project_orders');
        return $query->result_array();
    }

    public function getProjectById($projectId)
    {
        $query = $this->db->get_where('project_orders', ['id' => $projectId]);
        return $query->row_array();
    }

    public function deleteProject($projectId)
    {
        $this->db->delete('project_orders', ['id' => $projectId]);
    }

    // ----------------- update project ----------------//

    public function updateProjectOrder($projectId, $data)
    {
        $this->db->where('id', $projectId);
        $this->db->update('project_orders', $data);
    }

    // ----------------- get complete project ------------------------ //
    public function get_completed_projects()
    {
        $this->db->where('project_status', 'success');
        $query = $this->db->get('project_orders');
        return $query->result_array();
    }

    // ----------------- get complete project ------------------------ //
    public function get_hold_projects()
    {
        $this->db->where('project_status', 'hold');
        $query = $this->db->get('project_orders');
        return $query->result_array();
    }

    public function get_complete_projects_user($user_id)
    {
        if (!empty($user_id)) {
            $this->db->where('project_status', 'success');
            $this->db->where('user_id', $user_id);
            $query = $this->db->get('project_orders');
            return $query->result_array();
        }

        return [];
    }

    public function get_active_projects_user($user_id)
    {
        if (!empty($user_id)) {
            $this->db->where('project_status', 'active');
            $this->db->where('user_id', $user_id);
            $query = $this->db->get('project_orders');
            return $query->result_array();
        }
        return [];
    }

    //----------------------- get hold projects by user -----------------//
    public function get_hold_projects_user($user_id)
    {
        if (!empty($user_id)) {
            $this->db->where('project_status', 'hold');
            $this->db->where('user_id', $user_id);
            $query = $this->db->get('project_orders');
            return $query->result_array();
        }
        return [];
    }

    //----------------------- pending Payments --------------------------------//
    public function get_pending_payments_by_user($user_id)
    {
        $this->db->select('payment_periods.*, project_orders.project_name, project_orders.mode_of_payment');
        $this->db->from('payment_periods');
        $this->db->join('project_orders', 'payment_periods.project_order_id = project_orders.id', 'left');
        $this->db->where('payment_periods.payment_status', 'pending');
        $this->db->where('payment_periods.user_id', $user_id);
        $query = $this->db->get();
        return $query->result_array();
    }

    //----------------------- Payment Periods Management --------------------------------//

    /**
     * Get all payment periods for a specific project
     */
    public function get_payment_periods_by_project($project_id)
    {
        $this->db->where('project_order_id', $project_id);
        $this->db->order_by('payment_date', 'ASC');
        $query = $this->db->get('payment_periods');
        return $query->result_array();
    }

    /**
     * Update a payment period
     */
    public function update_payment_period($period_id, $data)
    {
        $this->db->where('id', $period_id);
        return $this->db->update('payment_periods', $data);
    }

    /**
     * Delete a payment period
     */
    public function delete_payment_period($period_id)
    {
        $this->db->where('id', $period_id);
        return $this->db->delete('payment_periods');
    }

    /**
     * Get a specific payment period by ID
     */
    public function get_payment_period_by_id($period_id)
    {
        $this->db->where('id', $period_id);
        $query = $this->db->get('payment_periods');
        return $query->row_array();
    }

    /**
     * Delete all payment periods for a project
     */
    public function delete_payment_periods_by_project($project_id)
    {
        $this->db->where('project_order_id', $project_id);
        return $this->db->delete('payment_periods');
    }

    /**
     * Count pending payments for a user
     */
    public function count_pending_payments_by_user($user_id)
    {
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'pending');
        return $this->db->count_all_results('payment_periods');
    }

    /**
     * Count completed payments for a user
     */
    public function count_completed_payments_by_user($user_id)
    {
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'success');
        return $this->db->count_all_results('payment_periods');
    }

    /**
     * Count active projects for a user
     */
    public function count_active_projects_by_user($user_id)
    {
        $this->db->where('user_id', $user_id);
        $this->db->where('project_status', 'active');
        return $this->db->count_all_results('project_orders');
    }

    /**
     * Sum total pending payment amount for a user
     */
    public function sum_pending_payment_amount_by_user($user_id)
    {
        $this->db->select_sum('amount');
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'pending');
        $query = $this->db->get('payment_periods');
        $result = $query->row();
        return $result->amount ? $result->amount : 0;
    }

    /**
     * Get completed payments for a user
     */
    public function get_completed_payments_by_user($user_id)
    {
        $this->db->select('payment_periods.*, project_orders.project_name, project_orders.mode_of_payment');
        $this->db->from('payment_periods');
        $this->db->join('project_orders', 'payment_periods.project_order_id = project_orders.id', 'left');
        $this->db->where('payment_periods.payment_status', 'success');
        $this->db->where('payment_periods.user_id', $user_id);
        $this->db->order_by('payment_periods.payment_date', 'DESC');
        $query = $this->db->get();
        return $query->result_array();
    }

    /**
     * Sum total completed payment amount for a user
     */
    public function sum_completed_payment_amount_by_user($user_id)
    {
        $this->db->select_sum('amount');
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'success');
        $query = $this->db->get('payment_periods');
        $result = $query->row();
        return $result->amount ? $result->amount : 0;
    }

}
