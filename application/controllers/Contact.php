<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Contact extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->helper('url');
    }

    public function index() {
        $data['title'] = 'Contact Us';
        $this->load->view('contact', $data);
    }

    public function submit() {
        // Load form validation library
        $this->load->library('form_validation');
    
        // Set validation rules
        $this->form_validation->set_rules('name', 'Name', 'required');
        $this->form_validation->set_rules('email', 'Email', 'required|valid_email');
        $this->form_validation->set_rules('phone', 'Phone', 'required|numeric|min_length[10]|max_length[10]');
        $this->form_validation->set_rules('services', 'Services', 'required');
        $this->form_validation->set_rules('message', 'Message', 'required');
    
        if ($this->form_validation->run() == FALSE) {
            // If validation fails, set error flag and reload form with SweetAlert
            $data['title'] = 'Contact Us';
            $data['error'] = true; // Set this to trigger the SweetAlert
            $this->load->view('contact', $data);
        } else {
            // If validation passes, transmit data to WhatsApp or proceed
            $name = $this->input->post('name');
            $email = $this->input->post('email');
            $phone = $this->input->post('phone');
            $services = $this->input->post('services');
            $message = $this->input->post('message');
    
            $whatsappMessage = "Name: $name\nEmail: $email\nPhone: $phone\nServices: $services\nMessage: $message";
            $whatsappUrl = "https://wa.me/918787388949?text=" . urlencode($whatsappMessage);
    
            redirect($whatsappUrl);
        }
    }    
    
}