<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Search extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model('Search_model');
        $this->load->model('Blog_model');
        $this->load->model('Store_model');
        $this->load->model('Portfolio_model');
        $this->load->model('Faq_model');
        $this->load->library('pagination');
        $this->load->helper(['url', 'text']);
    }

    public function index($page = 1)
    {
        $search_query = $this->input->get('q');
        $page = (int)($page ?: $this->input->get('page') ?: 1);
        $per_page = 10;
        $offset = ($page - 1) * $per_page;

        $data['search_query'] = $search_query;
        $data['title'] = 'Search Results | ArKnox';

        if (empty($search_query)) {
            $data['results'] = [];
            $data['total_results'] = 0;
            $data['pagination'] = '';
        } else {
            // Get search results from different sources
            $blog_results = $this->search_blog_posts($search_query);
            $store_results = $this->search_store_products($search_query);
            $page_results = $this->search_static_pages($search_query);
            $portfolio_results = $this->search_portfolio($search_query);
            $faq_results = $this->search_faqs($search_query);

            // Combine all results
            $all_results = array_merge($blog_results, $store_results, $page_results, $portfolio_results, $faq_results);

            // Sort by relevance (you can implement a scoring system here)
            usort($all_results, function($a, $b) {
                return strcmp($a['title'], $b['title']);
            });

            $data['total_results'] = count($all_results);
            $data['results'] = array_slice($all_results, $offset, $per_page);

            // Setup pagination
            $config['base_url'] = base_url('search/page/');
            $config['total_rows'] = $data['total_results'];
            $config['per_page'] = $per_page;
            $config['use_page_numbers'] = TRUE;
            $config['suffix'] = '?q=' . urlencode($search_query);
            $config['first_url'] = base_url('search?q=' . urlencode($search_query));

            // Pagination styling
            $config['full_tag_open'] = '<nav><ul class="pagination justify-content-center">';
            $config['full_tag_close'] = '</ul></nav>';
            $config['first_link'] = 'First';
            $config['last_link'] = 'Last';
            $config['first_tag_open'] = '<li class="page-item">';
            $config['first_tag_close'] = '</li>';
            $config['prev_link'] = '&laquo;';
            $config['prev_tag_open'] = '<li class="page-item">';
            $config['prev_tag_close'] = '</li>';
            $config['next_link'] = '&raquo;';
            $config['next_tag_open'] = '<li class="page-item">';
            $config['next_tag_close'] = '</li>';
            $config['last_tag_open'] = '<li class="page-item">';
            $config['last_tag_close'] = '</li>';
            $config['cur_tag_open'] = '<li class="page-item active"><span class="page-link">';
            $config['cur_tag_close'] = '</span></li>';
            $config['num_tag_open'] = '<li class="page-item">';
            $config['num_tag_close'] = '</li>';
            $config['attributes'] = ['class' => 'page-link'];

            $this->pagination->initialize($config);
            $data['pagination'] = $this->pagination->create_links();
        }

        $data['current_page'] = $page;
        $this->load->view('search_results', $data);
    }

    private function search_blog_posts($query)
    {
        $this->db->select('bp.*, bc.name as category_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
        $this->db->where('bp.status', 'published');
        $this->db->group_start();
        $this->db->like('bp.title', $query);
        $this->db->or_like('bp.content', $query);
        $this->db->or_like('bp.excerpt', $query);
        $this->db->group_end();
        $this->db->order_by('bp.published_at', 'DESC');
        $this->db->limit(20); // Limit to prevent too many results

        $posts = $this->db->get()->result_array();
        $results = [];

        foreach ($posts as $post) {
            $results[] = [
                'type' => 'blog',
                'title' => $post['title'],
                'description' => character_limiter(strip_tags($post['excerpt'] ?: $post['content']), 150),
                'url' => base_url('blog/post/' . $post['slug']),
                'category' => $post['category_name'],
                'date' => $post['published_at']
            ];
        }

        return $results;
    }

    private function search_store_products($query)
    {
        $products = $this->Store_model->get_all_products(20, 0, [
            'status' => 'active',
            'search' => $query
        ]);

        $results = [];
        foreach ($products as $product) {
            $results[] = [
                'type' => 'store',
                'title' => $product['title'],
                'description' => character_limiter(strip_tags($product['description']), 150),
                'url' => base_url('store/product/' . $product['slug']),
                'category' => $product['category_name'],
                'price' => $product['price']
            ];
        }

        return $results;
    }

    private function search_static_pages($query)
    {
        $pages = [
            [
                'title' => 'About Us',
                'description' => 'Learn more about ArKnox, our mission, vision, and team.',
                'url' => base_url('about'),
                'keywords' => 'about us company mission vision team arknox'
            ],
            [
                'title' => 'Services',
                'description' => 'Explore our web development, mobile app development, and digital services.',
                'url' => base_url('services'),
                'keywords' => 'services web development mobile app development digital solutions'
            ],
            [
                'title' => 'Contact Us',
                'description' => 'Get in touch with us for your project requirements and queries.',
                'url' => base_url('contact'),
                'keywords' => 'contact us get in touch support help'
            ],
            [
                'title' => 'Portfolio',
                'description' => 'View our portfolio of completed projects and case studies.',
                'url' => base_url('portfolio'),
                'keywords' => 'portfolio projects case studies work examples'
            ],
            [
                'title' => 'FAQ',
                'description' => 'Frequently asked questions and answers about our services.',
                'url' => base_url('faq'),
                'keywords' => 'faq frequently asked questions help support'
            ],
            [
                'title' => 'Testimonials',
                'description' => 'Read what our clients say about our services and work quality.',
                'url' => base_url('testimonials'),
                'keywords' => 'testimonials reviews client feedback'
            ],
            [
                'title' => 'Terms & Conditions',
                'description' => 'Read our terms and conditions for using our services.',
                'url' => base_url('terms'),
                'keywords' => 'terms conditions legal policy'
            ],
            [
                'title' => 'Privacy Policy',
                'description' => 'Our privacy policy and how we handle your data.',
                'url' => base_url('privacy'),
                'keywords' => 'privacy policy data protection'
            ]
        ];

        $results = [];
        foreach ($pages as $page) {
            if (stripos($page['title'], $query) !== false || 
                stripos($page['description'], $query) !== false || 
                stripos($page['keywords'], $query) !== false) {
                $results[] = [
                    'type' => 'page',
                    'title' => $page['title'],
                    'description' => $page['description'],
                    'url' => $page['url'],
                    'category' => 'Website Page'
                ];
            }
        }

        return $results;
    }

    private function search_portfolio($query)
    {
        $this->db->select('*');
        $this->db->from('portfolio_projects');
        $this->db->group_start();
        $this->db->like('title', $query);
        $this->db->or_like('description', $query);
        $this->db->group_end();
        $this->db->limit(10);

        $projects = $this->db->get()->result_array();
        $results = [];

        foreach ($projects as $project) {
            $results[] = [
                'type' => 'portfolio',
                'title' => $project['title'],
                'description' => character_limiter(strip_tags($project['description']), 150),
                'url' => base_url('portfolio#project-' . $project['id']),
                'category' => ucfirst($project['category']) . ' Project'
            ];
        }

        return $results;
    }

    private function search_faqs($query)
    {
        $this->db->select('*');
        $this->db->from('faqs');
        $this->db->group_start();
        $this->db->like('question', $query);
        $this->db->or_like('answer', $query);
        $this->db->group_end();
        $this->db->limit(10);

        $faqs = $this->db->get()->result_array();
        $results = [];

        foreach ($faqs as $faq) {
            $results[] = [
                'type' => 'faq',
                'title' => $faq['question'],
                'description' => character_limiter(strip_tags($faq['answer']), 150),
                'url' => base_url('faq#faq-' . $faq['id']),
                'category' => 'FAQ'
            ];
        }

        return $results;
    }

    /**
     * AJAX endpoint for search suggestions
     */
    public function suggestions()
    {
        $query = $this->input->get('q');

        if (empty($query) || strlen($query) < 2) {
            echo json_encode([]);
            return;
        }

        $suggestions = $this->Search_model->get_search_suggestions($query, 8);

        header('Content-Type: application/json');
        echo json_encode($suggestions);
    }

    /**
     * AJAX endpoint for quick search results
     */
    public function quick_search()
    {
        $query = $this->input->get('q');

        if (empty($query)) {
            echo json_encode(['results' => [], 'total' => 0]);
            return;
        }

        // Get limited results for quick preview
        $blog_results = $this->search_blog_posts($query);
        $store_results = $this->search_store_products($query);
        $page_results = $this->search_static_pages($query);

        $all_results = array_merge(
            array_slice($blog_results, 0, 3),
            array_slice($store_results, 0, 3),
            array_slice($page_results, 0, 2)
        );

        header('Content-Type: application/json');
        echo json_encode([
            'results' => $all_results,
            'total' => count($all_results),
            'search_url' => base_url('search?q=' . urlencode($query))
        ]);
    }
}
