<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Seo_model extends CI_Model
{
    const MAX_AMOUNT = 1000000;
    const DUE_DAYS = 7;

    public function get_all()
    {
        $month = date('Y-m');
        return $this->db->select('o.*, u.first_name, u.last_name, u.email,
                p.id AS current_period_id, p.amount AS current_amount, p.payment_status AS current_status')
            ->from('project_orders o')
            ->join('users u', 'u.id = o.user_id', 'left')
            ->join('payment_periods p', "p.project_order_id = o.id AND p.billing_month = " . $this->db->escape($month), 'left')
            ->where('o.service_type', 'seo')
            ->order_by('o.id', 'DESC')
            ->get()->result_array();
    }

    public function get($id)
    {
        return $this->db->get_where('project_orders', ['id' => (int) $id, 'service_type' => 'seo'])->row_array();
    }

    public function get_periods($order_id)
    {
        return $this->db->where('project_order_id', (int) $order_id)
            ->order_by('billing_month', 'DESC')->order_by('id', 'DESC')
            ->get('payment_periods')->result_array();
    }

    public function create($user_id, $name, $amount, $start_date, $gst_applicable)
    {
        $this->db->insert('project_orders', [
            'user_id' => (int) $user_id,
            'project_name' => $name,
            'project_purpose' => 'Monthly SEO service',
            'project_status' => 'active',
            'project_start_date' => $start_date,
            'project_end_date' => $start_date,
            'project_price' => $amount,
            'mode_of_payment' => 'online',
            'payment_structure' => 'monthly',
            'gst_applicable' => $gst_applicable ? 1 : 0,
            'service_type' => 'seo',
            'monthly_amount' => $amount,
            'billing_day' => min(28, (int) date('j', strtotime($start_date))),
        ]);
        return $this->db->insert_id();
    }

    /** Changes the amount for coming months; optionally the current unpaid bill too. */
    public function set_monthly_amount($id, $amount, $apply_to_unpaid)
    {
        $this->db->where(['id' => (int) $id, 'service_type' => 'seo'])
            ->update('project_orders', ['monthly_amount' => $amount, 'project_price' => $amount]);

        if ($apply_to_unpaid) {
            $this->db->where(['project_order_id' => (int) $id, 'payment_status' => 'pending'])
                ->where('billing_month IS NOT NULL', null, false)
                ->update('payment_periods', ['amount' => $amount]);
        }
    }

    /** Only an unpaid month of an SEO service can be re-priced. */
    public function set_period_amount($period_id, $amount)
    {
        $period = $this->db->select('p.id')
            ->from('payment_periods p')
            ->join('project_orders o', 'o.id = p.project_order_id')
            ->where(['p.id' => (int) $period_id, 'p.payment_status' => 'pending', 'o.service_type' => 'seo'])
            ->get()->row_array();
        if (!$period) {
            return false;
        }
        $this->db->where('id', $period['id'])->update('payment_periods', ['amount' => $amount]);
        return true;
    }

    /** Deletes a service and its unpaid bills. Refused once any month is paid: those invoices must stay. */
    public function delete($id)
    {
        $id = (int) $id;
        $paid = $this->db->where(['project_order_id' => $id])->where('payment_status !=', 'pending')->count_all_results('payment_periods');
        if ($paid > 0 || !$this->get($id)) {
            return false;
        }
        $this->db->trans_start();
        $this->db->delete('payment_periods', ['project_order_id' => $id, 'payment_status' => 'pending']);
        $this->db->delete('project_orders', ['id' => $id, 'service_type' => 'seo']);
        $this->db->trans_complete();
        return $this->db->trans_status();
    }

    public function set_status($id, $status)
    {
        $this->db->where(['id' => (int) $id, 'service_type' => 'seo'])
            ->update('project_orders', ['project_status' => $status]);
    }

    /**
     * Creates this month's bill for every active SEO service whose billing day has come.
     * The unique (project_order_id, billing_month) key makes repeated runs safe.
     * Returns the new payment period ids.
     */
    public function generate_due_bills($today = null)
    {
        $today = $today ?: date('Y-m-d');
        $month = substr($today, 0, 7);
        $day = (int) substr($today, 8, 2);

        $services = $this->db->where(['service_type' => 'seo', 'project_status' => 'active'])
            ->where('project_start_date <=', $today)
            ->where('billing_day <=', $day)
            ->get('project_orders')->result_array();

        $created = [];
        foreach ($services as $s) {
            $billDate = $month . '-' . str_pad($s['billing_day'], 2, '0', STR_PAD_LEFT);
            $row = [
                'user_id' => $s['user_id'],
                'project_order_id' => $s['id'],
                'payment_date' => $billDate,
                'last_payment_date' => date('Y-m-d', strtotime($billDate . ' +' . self::DUE_DAYS . ' days')),
                'payment_status' => 'pending',
                'amount' => $s['monthly_amount'],
                'currency' => 'INR',
                'label' => $s['project_name'] . ' - ' . date('F Y', strtotime($billDate)),
                'billing_month' => $month,
            ];
            $this->db->query(str_replace('INSERT INTO', 'INSERT IGNORE INTO', $this->db->insert_string('payment_periods', $row)));
            if ($this->db->affected_rows() > 0) {
                $created[] = $this->db->insert_id();
            }
        }
        return $created;
    }

    public function notify_new_bills(array $period_ids)
    {
        if (!$period_ids) {
            return;
        }
        $this->load->helper('mail');
        $rows = $this->db->select('p.*, o.gst_applicable, u.first_name, u.email')
            ->from('payment_periods p')
            ->join('project_orders o', 'o.id = p.project_order_id')
            ->join('users u', 'u.id = p.user_id')
            ->where_in('p.id', array_map('intval', $period_ids))
            ->get()->result_array();

        foreach ($rows as $row) {
            if (empty($row['email'])) {
                continue;
            }
            send_template_mail($row['email'], 'Your bill: ' . $row['label'], 'emails/seo_bill_ready', [
                'user_name' => $row['first_name'] ?: 'Customer',
                'label' => $row['label'],
                'amount' => number_format($row['amount'], 2),
                'gst_note' => $row['gst_applicable'] ? '18% GST' : '',
                'due_date' => date('j F Y', strtotime($row['last_payment_date'])),
                'pay_url' => base_url('users/pending_payment'),
            ], 'ArKnox');
        }
    }

    public static function valid_amount($value)
    {
        return is_numeric($value) && $value > 0 && $value <= self::MAX_AMOUNT
            && preg_match('/^\d+(\.\d{1,2})?$/', (string) $value);
    }
}
