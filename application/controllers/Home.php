<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Home extends CI_Controller
{
    /**
     * Check if maintenance mode is active
     */
    private function check_maintenance_mode()
    {
        // Load database
        $this->load->database();

        // Check if maintenance settings exist in database
        $query = $this->db->get_where('settings', array('key' => 'maintenance_settings'));

        if ($query->num_rows() > 0) {
            $maintenance_settings = json_decode($query->row()->value, true);
        } else {
            // Default settings if not found
            $maintenance_settings = array(
                'is_active' => false,
                'title' => 'Site Under Maintenance',
                'message' => 'Our website is currently undergoing maintenance. Please check back later.'
            );
        }

        // Check if maintenance mode is active
        if (isset($maintenance_settings['is_active']) && $maintenance_settings['is_active']) {
            // Allow admin access - check if user is logged in as admin
            $this->load->library('session');
            $logged_in = $this->session->userdata('logged_in');
            $user_role = $this->session->userdata('user_role');

            if ($logged_in && $user_role == 'admin') {
                return; // Allow admin to access the site
            }

            // Check if current request is for admin login page or admin area
            $current_uri = $_SERVER['REQUEST_URI'];
            if (strpos($current_uri, 'login') !== false ||
                strpos($current_uri, 'admin') !== false ||
                strpos($current_uri, 'Login') !== false) {
                return; // Allow access to login page and admin area
            }

            // Show maintenance page for all other users
            $data = array(
                'title' => isset($maintenance_settings['title']) ? $maintenance_settings['title'] : 'Site Under Maintenance',
                'message' => isset($maintenance_settings['message']) ? $maintenance_settings['message'] : 'Our website is currently undergoing maintenance. Please check back later.'
            );

            // Set HTTP 503 status
            http_response_code(503);

            // Load maintenance view and exit
            $this->load->view('maintenance', $data);
            exit;
        }
    }

    public function index()
    {
        // Check maintenance mode
        $this->check_maintenance_mode();

        // Load models
        $this->load->model('Faq_model');
        $this->load->model('Image_model');
        $this->load->model('Testimonial_model');
        $this->load->model('Head_code_model');
        $this->load->model('Footer_code_model');
        $this->load->model('Json_code_model');

        // Create local variables to avoid IDE warnings
        $faq_model = $this->Faq_model;
        $image_model = $this->Image_model;
        $testimonial_model = $this->Testimonial_model;
        $head_code_model = $this->Head_code_model;
        $footer_code_model = $this->Footer_code_model;
        $json_code_model = $this->Json_code_model;

        // Get testimonials
        $data['video_testimonials'] = $testimonial_model->get_testimonials();

        // Note: Portfolio projects are now loaded via AJAX to improve page load time
        // See get_projects_ajax() method

        // Get header tag
        $data['head_code'] = $head_code_model->get_head_code();

        // Get footer tag
        $data['footer_code'] = $footer_code_model->get_footer_code();

        // Get JSON head schema tag
        $data['json_code'] = $json_code_model->get_json_code();

        // Get uploaded images from the database
        $data['images'] = $image_model->get_images();

        // Get FAQ data from the model
        $data['faqs'] = $faq_model->get_faqs();

        $this->load->view('home', $data);
    }

    public function about()
    {
        $title['title'] = 'Arknox | About us';
        $this->load->view('about', $title);
    }

    public function services()
    {
        $title['title'] = 'Arknox | Services';
        $this->load->view('services', $title);
    }

    public function contact()
    {
        $title['title'] = 'Arknox | Contact Us';
        $this->load->view('contact', $title);
    }

    public function project_terms()
    {
        $title['title'] = 'Arknox | Project Terms & Conditions';
        $this->load->view('project_terms', $title);
    }

    public function terms()
    {
        $title['title'] = 'Arknox | Terms & Conditions';
        $this->load->view('terms', $title);
    }

    public function privacy()
    {
        $title['title'] = 'Arknox | privacy policy';
        $this->load->view('privacy', $title);
    }

    public function return()
    {
        $data['title'] = 'Arknox | Return policy';
        $this->load->view('return', $data);
    }

    public function refund_cancellation_policy()
    {
        $title['title'] = 'Arknox | Refund cancellation policy';
        $this->load->view('refund_cancellation', $title);
    }

    public function shipping()
    {
        $title['title'] = 'Arknox | Shipping policy';
        $this->load->view('shipping', $title);
    }

    public function testimonials()
    {
        // Load required models
        $this->load->model('Testimonial_model');
        $this->load->model('Head_code_model');
        $this->load->model('Footer_code_model');
        $this->load->model('Json_code_model');

        // Create local variables to avoid IDE warnings
        $testimonial_model = $this->Testimonial_model;
        $head_code_model = $this->Head_code_model;
        $footer_code_model = $this->Footer_code_model;
        $json_code_model = $this->Json_code_model;

        // Get testimonials data
        $data['video_testimonials'] = $testimonial_model->get_testimonials();

        // Get header tag
        $data['head_code'] = $head_code_model->get_head_code();

        // Get footer tag
        $data['footer_code'] = $footer_code_model->get_footer_code();

        // Get JSON head schema tag
        $data['json_code'] = $json_code_model->get_json_code();

        $data['title'] = 'Arknox | Testimonials';
        $this->load->view('testimonials', $data);
    }

    public function certificate()
    {
        $title['title'] = 'Arknox | Our Certificate';
        $this->load->view('certificate', $title);
    }

    public function portfolio()
    {
        // Load portfolio projects
        $this->load->model('Portfolio_model');
        $portfolio_model = $this->Portfolio_model;
        $data['web_projects'] = $portfolio_model->get_projects_by_category('web');
        $data['app_projects'] = $portfolio_model->get_projects_by_category('app');

        $data['title'] = 'Arknox | Our portfolio';
        $this->load->view('portfolio', $data);
    }

    public function faq()
    {
        // Load the FAQ model
        $this->load->model('Faq_model');
        $faq_model = $this->Faq_model;

        // Get FAQ data from the model
        $data['faqs'] = $faq_model->get_faqs();

        $data['title'] = 'Arknox | Faq';
        // $data['title'] = 'Arknox | FAQs';
        $this->load->view('faq', $data);
    }

    public function ceo()
    {
        $data['title'] = 'Arknox | CEO Profile - Akash Hossain';
        $this->load->view('ceo', $data);
    }

    /**
     * AJAX endpoint to fetch portfolio projects
     * This method returns project data in JSON format for lazy loading
     */
    public function get_projects_ajax()
    {
        // Load portfolio projects
        $this->load->model('Portfolio_model');
        $portfolio_model = $this->Portfolio_model;

        // Get projects with their images
        $web_projects = $portfolio_model->get_projects_by_category('web');
        $app_projects = $portfolio_model->get_projects_by_category('app');

        // Make sure each project has its images
        foreach ($web_projects as &$project) {
            if (!isset($project['images'])) {
                $project['images'] = $portfolio_model->get_project_images($project['id']);
            }
        }

        foreach ($app_projects as &$project) {
            if (!isset($project['images'])) {
                $project['images'] = $portfolio_model->get_project_images($project['id']);
            }
        }

        // Return JSON response
        $response = [
            'status' => 'success',
            'web_projects' => $web_projects,
            'app_projects' => $app_projects
        ];

        header('Content-Type: application/json');
        echo json_encode($response);
        exit;
    }

}