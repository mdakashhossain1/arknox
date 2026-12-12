<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class ErrorControllers extends CI_Controller {

    public function index() {
        $title['title'] = 'Arknox | Error 404';
        $this->load->view('error_pages/page404', $title);
    }

    public function override_internal_server_error(){
        $title['title'] = 'Arknox | Error 500';
        $this->load->view('error_pages/page500', $title);
    }
}