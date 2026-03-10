<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Blog extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();

        // Check maintenance mode
        $this->check_maintenance_mode();

        $this->load->model('Blog_model');
        $this->load->model('Head_code_model');
        $this->load->model('Footer_code_model');
        $this->load->model('Json_code_model');
        $this->load->library(['pagination', 'session']);
        $this->load->helper(['url', 'text']);
    }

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

    public function index($page = 1)
    {
        $per_page = 10;
        $offset = ($page - 1) * $per_page;

        // Get published posts
        $data['posts'] = $this->Blog_model->get_all_posts($per_page, $offset, 'published');
        $total_posts = $this->Blog_model->get_posts_count('published');

        // Pagination configuration
        $config['base_url'] = base_url('blog/page/');
        $config['total_rows'] = $total_posts;
        $config['per_page'] = $per_page;
        $config['use_page_numbers'] = TRUE;
        $config['page_query_string'] = FALSE;
        $config['uri_segment'] = 3;

        // Pagination styling
        $config['full_tag_open'] = '<nav><ul class="pagination justify-content-center">';
        $config['full_tag_close'] = '</ul></nav>';
        $config['first_link'] = 'First';
        $config['first_tag_open'] = '<li class="page-item">';
        $config['first_tag_close'] = '</li>';
        $config['last_link'] = 'Last';
        $config['last_tag_open'] = '<li class="page-item">';
        $config['last_tag_close'] = '</li>';
        $config['next_link'] = 'Next';
        $config['next_tag_open'] = '<li class="page-item">';
        $config['next_tag_close'] = '</li>';
        $config['prev_link'] = 'Previous';
        $config['prev_tag_open'] = '<li class="page-item">';
        $config['prev_tag_close'] = '</li>';
        $config['cur_tag_open'] = '<li class="page-item active"><span class="page-link">';
        $config['cur_tag_close'] = '</span></li>';
        $config['num_tag_open'] = '<li class="page-item">';
        $config['num_tag_close'] = '</li>';
        $config['attributes'] = ['class' => 'page-link'];

        $this->pagination->initialize($config);
        $data['pagination'] = $this->pagination->create_links();

        // Get categories for sidebar
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['recent_posts'] = $this->Blog_model->get_all_posts(5, 0, 'published');

        // Get header, footer, and JSON code
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $data['json_code'] = $this->Json_code_model->get_json_code();

        $data['title'] = 'Blog - Latest Posts';
        $data['meta_description'] = 'Read our latest blog posts and stay updated with industry insights and news.';

        $this->load->view('blog/index', $data);
    }

    public function post($slug)
    {
        $data['post'] = $this->Blog_model->get_post_by_slug($slug);

        if (!$data['post'] || $data['post']['status'] != 'published') {
            show_404();
            return;
        }

        // Session-based view tracking to prevent duplicate counts
        $post_id = $data['post']['id'];
        $viewed_posts_key = 'viewed_posts';
        
        // Get viewed posts from session or initialize empty array
        $viewed_posts = $this->session->userdata($viewed_posts_key);
        if (!is_array($viewed_posts)) {
            $viewed_posts = array();
        }
        
        // Only increment view count if user hasn't viewed this post in current session
        if (!in_array($post_id, $viewed_posts)) {
            $this->Blog_model->increment_views($post_id);
            
            // Add post to viewed posts in session
            $viewed_posts[] = $post_id;
            $this->session->set_userdata($viewed_posts_key, $viewed_posts);
        }

        // Get related posts (same category)
        $data['related_posts'] = [];
        if ($data['post']['category_id']) {
            $data['related_posts'] = $this->Blog_model->get_posts_by_category(
                $data['post']['category_slug'],
                4,
                0
            );
            // Remove current post from related posts
            $data['related_posts'] = array_filter($data['related_posts'], function($post) use ($data) {
                return $post['id'] != $data['post']['id'];
            });
        }

        // Get categories for sidebar
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['recent_posts'] = $this->Blog_model->get_all_posts(5, 0, 'published');

        // Get header, footer, and JSON code
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $data['json_code'] = $this->Json_code_model->get_json_code();

        $data['title'] = $data['post']['meta_title'] ?: $data['post']['title'];
        $data['meta_description'] = $data['post']['meta_description'] ?:
            character_limiter(strip_tags($data['post']['excerpt'] ?: $data['post']['content']), 160);

        $this->load->view('blog/single', $data);
    }

    public function category($slug, $page = 1)
    {
        $data['category'] = $this->Blog_model->get_category_by_slug($slug);

        if (!$data['category']) {
            show_404();
            return;
        }

        $per_page = 10;
        $offset = ($page - 1) * $per_page;

        $data['posts'] = $this->Blog_model->get_posts_by_category($slug, $per_page, $offset);

        // Pagination for category
        $total_posts = count($this->Blog_model->get_posts_by_category($slug));

        $config['base_url'] = base_url('blog/category/' . $slug . '/page/');
        $config['total_rows'] = $total_posts;
        $config['per_page'] = $per_page;
        $config['use_page_numbers'] = TRUE;
        $config['uri_segment'] = 5;

        // Same pagination styling as index
        $config['full_tag_open'] = '<nav><ul class="pagination justify-content-center">';
        $config['full_tag_close'] = '</ul></nav>';
        $config['attributes'] = ['class' => 'page-link'];

        $this->pagination->initialize($config);
        $data['pagination'] = $this->pagination->create_links();

        // Get categories for sidebar
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['recent_posts'] = $this->Blog_model->get_all_posts(5, 0, 'published');

        // Get header, footer, and JSON code
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $data['json_code'] = $this->Json_code_model->get_json_code();

        $data['title'] = 'Blog - ' . $data['category']['name'];
        $data['meta_description'] = $data['category']['description'] ?:
            'Browse blog posts in the ' . $data['category']['name'] . ' category.';

        $this->load->view('blog/category', $data);
    }

    public function tag($slug, $page = 1)
    {
        $data['tag'] = $this->Blog_model->get_tag_by_slug($slug);

        if (!$data['tag']) {
            show_404();
            return;
        }

        $per_page = 10;
        $offset = ($page - 1) * $per_page;

        $data['posts'] = $this->Blog_model->get_posts_by_tag($slug, $per_page, $offset);

        // Pagination for tag
        $total_posts = count($this->Blog_model->get_posts_by_tag($slug));

        $config['base_url'] = base_url('blog/tag/' . $slug . '/page/');
        $config['total_rows'] = $total_posts;
        $config['per_page'] = $per_page;
        $config['use_page_numbers'] = TRUE;
        $config['uri_segment'] = 5;

        // Same pagination styling
        $config['full_tag_open'] = '<nav><ul class="pagination justify-content-center">';
        $config['full_tag_close'] = '</ul></nav>';
        $config['attributes'] = ['class' => 'page-link'];

        $this->pagination->initialize($config);
        $data['pagination'] = $this->pagination->create_links();

        // Get categories for sidebar
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['recent_posts'] = $this->Blog_model->get_all_posts(5, 0, 'published');

        // Get header, footer, and JSON code
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $data['json_code'] = $this->Json_code_model->get_json_code();

        $data['title'] = 'Blog - Posts tagged with "' . $data['tag']['name'] . '"';
        $data['meta_description'] = 'Browse blog posts tagged with "' . $data['tag']['name'] . '".';

        $this->load->view('blog/tag', $data);
    }

    public function search()
    {
        // Load form validation library
        $this->load->library('form_validation');
        
        $query = $this->input->get('q');
        $data['search_query'] = $query;
        $data['posts'] = [];
        $data['validation_errors'] = [];
        
        // Set validation rules
        $this->form_validation->set_rules('q', 'Search Query', 'trim|required|min_length[3]');
        
        // Run validation
        if ($this->form_validation->run() === FALSE) {
            // Store validation errors
            $data['validation_errors']['q'] = form_error('q');
        } elseif ($query) {
            $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug, u.username as author_name');
            $this->db->from('blog_posts bp');
            $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
            $this->db->join('users u', 'bp.author_id = u.id', 'left');
            $this->db->where('bp.status', 'published');
            $this->db->group_start();
            $this->db->like('bp.title', $query);
            $this->db->or_like('bp.content', $query);
            $this->db->or_like('bp.excerpt', $query);
            $this->db->group_end();
            $this->db->order_by('bp.published_at', 'DESC');

            $query_result = $this->db->get();
            $data['posts'] = $query_result->result_array();

            // Get tags for each post
            foreach ($data['posts'] as &$post) {
                $post['tags'] = $this->Blog_model->get_post_tags($post['id']);
            }
        }

        // Get categories for sidebar
        $data['categories'] = $this->Blog_model->get_all_categories();
        $data['recent_posts'] = $this->Blog_model->get_all_posts(5, 0, 'published');

        // Get header, footer, and JSON code
        $data['head_code'] = $this->Head_code_model->get_head_code();
        $data['footer_code'] = $this->Footer_code_model->get_footer_code();
        $data['json_code'] = $this->Json_code_model->get_json_code();

        $data['title'] = 'Blog Search Results';
        $data['meta_description'] = 'Search results for blog posts.';

        $this->load->view('blog/search', $data);
    }
}
