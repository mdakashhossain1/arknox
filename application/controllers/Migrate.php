<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Migrate extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->library('migration');
    }

    public function index() {
        // Only allow this to be run in development environment
        if (ENVIRONMENT !== 'development') {
            show_error('Migration is only available in development environment.');
            return;
        }

        if ($this->migration->current() === FALSE) {
            show_error($this->migration->error_string());
        } else {
            echo 'Migration completed successfully.';
        }
    }
}
