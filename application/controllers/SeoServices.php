<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * Monthly SEO services. Each month an unpaid bill (a payment period) is created from the
 * service's current monthly amount; clients pay it through the normal payment pages.
 */
class SeoServices extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        if (!$this->session->userdata('logged_in') || $this->session->userdata('user_role') != 'admin') {
            redirect('login');
        }
        $this->load->model('Seo_model');
        $this->load->model('User_model');
        $this->load->helper(['url', 'mail']);
    }

    public function index()
    {
        $this->Seo_model->notify_new_bills($this->Seo_model->generate_due_bills());

        if (!$this->session->userdata('seo_csrf')) {
            $this->session->set_userdata('seo_csrf', bin2hex(random_bytes(32)));
        }

        $this->load->view('admin/seo_services', [
            'title' => 'SEO Services',
            'services' => $this->Seo_model->get_all(),
            'users' => $this->User_model->get_all_users(),
            'csrf' => $this->session->userdata('seo_csrf'),
        ]);
    }

    public function periods($id)
    {
        $service = $this->Seo_model->get($id);
        $this->json($service ? ['status' => 'success', 'periods' => $this->Seo_model->get_periods($id)] : ['status' => 'error', 'message' => 'Service not found.']);
    }

    public function create()
    {
        $this->guard();
        $user_id = (int) $this->input->post('user_id');
        $name = trim((string) $this->input->post('service_name')) ?: 'SEO Service';
        $amount = $this->input->post('monthly_amount');
        $start = (string) $this->input->post('start_date');

        if (!$this->User_model->getUserById($user_id)) {
            return $this->json(['status' => 'error', 'message' => 'Choose a client.']);
        }
        if (!Seo_model::valid_amount($amount)) {
            return $this->json(['status' => 'error', 'message' => 'Enter a monthly amount between 1 and 10,00,000.']);
        }
        $date = DateTime::createFromFormat('Y-m-d', $start);
        if (!$date || $date->format('Y-m-d') !== $start) {
            return $this->json(['status' => 'error', 'message' => 'Enter a valid start date.']);
        }
        if (mb_strlen($name) > 120) {
            return $this->json(['status' => 'error', 'message' => 'Service name is too long.']);
        }

        $this->Seo_model->create($user_id, $name, $amount, $start, $this->input->post('gst_applicable') !== '0');
        $this->Seo_model->notify_new_bills($this->Seo_model->generate_due_bills());
        $this->json(['status' => 'success', 'message' => 'SEO service added.']);
    }

    public function amount()
    {
        $this->guard();
        $id = (int) $this->input->post('service_id');
        $amount = $this->input->post('monthly_amount');
        if (!$this->Seo_model->get($id)) {
            return $this->json(['status' => 'error', 'message' => 'Service not found.']);
        }
        if (!Seo_model::valid_amount($amount)) {
            return $this->json(['status' => 'error', 'message' => 'Enter a monthly amount between 1 and 10,00,000.']);
        }
        $this->Seo_model->set_monthly_amount($id, $amount, $this->input->post('apply_to_unpaid') === '1');
        $this->json(['status' => 'success', 'message' => 'Monthly amount updated.']);
    }

    public function period_amount()
    {
        $this->guard();
        $amount = $this->input->post('amount');
        if (!Seo_model::valid_amount($amount)) {
            return $this->json(['status' => 'error', 'message' => 'Enter an amount between 1 and 10,00,000.']);
        }
        if (!$this->Seo_model->set_period_amount((int) $this->input->post('period_id'), $amount)) {
            return $this->json(['status' => 'error', 'message' => 'Only an unpaid month can be changed.']);
        }
        $this->json(['status' => 'success', 'message' => 'Amount for this month updated.']);
    }

    public function status()
    {
        $this->guard();
        $id = (int) $this->input->post('service_id');
        $status = $this->input->post('status');
        if (!$this->Seo_model->get($id) || !in_array($status, ['active', 'hold', 'success'], true)) {
            return $this->json(['status' => 'error', 'message' => 'Invalid request.']);
        }
        $this->Seo_model->set_status($id, $status);
        if ($status === 'active') {
            $this->Seo_model->notify_new_bills($this->Seo_model->generate_due_bills());
        }
        $this->json(['status' => 'success', 'message' => 'Service updated.']);
    }

    public function delete()
    {
        $this->guard();
        if (!$this->Seo_model->delete((int) $this->input->post('service_id'))) {
            return $this->json(['status' => 'error', 'message' => 'This service has paid months, so it cannot be deleted. Use Stop instead.']);
        }
        $this->json(['status' => 'success', 'message' => 'Service deleted.']);
    }

    private function guard()
    {
        $expected = (string) $this->session->userdata('seo_csrf');
        if ($this->input->method() !== 'post' || $expected === '' || !hash_equals($expected, (string) $this->input->post('csrf'))) {
            $this->json(['status' => 'error', 'message' => 'Session expired. Reload the page and try again.'], 403);
            $this->output->_display();
            exit;
        }
    }

    private function json(array $data, $code = 200)
    {
        $this->output->set_status_header($code)->set_content_type('application/json')->set_output(json_encode($data));
    }
}
