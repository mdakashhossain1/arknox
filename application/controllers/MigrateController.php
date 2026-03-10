<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class MigrateController extends CI_Controller {

    public function __construct() {
        parent::__construct();
        $this->load->library('migration');
    }

    /**
     * Run all migrations
     */
    public function index() {
        // Check if this is a CLI request
        if (!$this->input->is_cli_request()) {
            echo "This script can only be accessed via CLI.";
            return;
        }

        if ($this->migration->current() === FALSE) {
            show_error($this->migration->error_string());
        } else {
            echo "All migrations have been run successfully.\n";
        }
    }

    /**
     * Run a specific migration version
     * 
     * @param int $version Migration version to run
     */
    public function version($version) {
        // Check if this is a CLI request
        if (!$this->input->is_cli_request()) {
            echo "This script can only be accessed via CLI.";
            return;
        }

        if ($this->migration->version($version) === FALSE) {
            show_error($this->migration->error_string());
        } else {
            echo "Migration to version {$version} has been run successfully.\n";
        }
    }

    /**
     * Run the latest migration
     */
    public function latest() {
        // Check if this is a CLI request
        if (!$this->input->is_cli_request()) {
            echo "This script can only be accessed via CLI.";
            return;
        }

        if ($this->migration->latest() === FALSE) {
            show_error($this->migration->error_string());
        } else {
            echo "Latest migration has been run successfully.\n";
        }
    }
}
