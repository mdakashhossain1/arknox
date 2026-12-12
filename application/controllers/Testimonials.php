<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Testimonials extends CI_Controller {

    public function __construct()
    {
        parent::__construct();
        // Load the Video_Testimonials_model
        $this->load->model('Video_Testimonials_model');
    }

    /**
     * Display the video testimonials section.
     */
    public function index()
    {
        // Fetch testimonials from the model
        $data['testimonials'] = $this->Video_Testimonials_model->get_all_testimonials();

        // Load the testimonials view and pass the data
        $this->load->view('video_testimonials_view', $data);
    }
}
