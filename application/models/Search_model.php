<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Search_model extends CI_Model
{
    public function __construct()
    {
        parent::__construct();
    }

    /**
     * Search across multiple content types
     */
    public function global_search($query, $limit = 50, $offset = 0)
    {
        $results = [];

        // Search blog posts
        $blog_results = $this->search_blog_posts($query, 10);
        $results = array_merge($results, $blog_results);

        // Search store products
        $store_results = $this->search_store_products($query, 10);
        $results = array_merge($results, $store_results);

        // Search portfolio projects
        $portfolio_results = $this->search_portfolio_projects($query, 10);
        $results = array_merge($results, $portfolio_results);

        // Search FAQs
        $faq_results = $this->search_faqs($query, 10);
        $results = array_merge($results, $faq_results);

        // Sort by relevance (basic implementation)
        usort($results, function($a, $b) {
            return $b['relevance'] - $a['relevance'];
        });

        return array_slice($results, $offset, $limit);
    }

    /**
     * Search blog posts
     */
    private function search_blog_posts($query, $limit = 10)
    {
        try {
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
            $this->db->limit($limit);

            $posts = $this->db->get()->result_array();
        } catch (Exception $e) {
            log_message('error', 'Search blog posts error: ' . $e->getMessage());
            $posts = [];
        }

        $results = [];

        foreach ($posts as $post) {
            $relevance = $this->calculate_relevance($query, $post['title'] . ' ' . $post['content']);
            $results[] = [
                'type' => 'blog',
                'title' => $post['title'],
                'description' => character_limiter(strip_tags($post['excerpt'] ?: $post['content']), 150),
                'url' => base_url('blog/post/' . $post['slug']),
                'category' => $post['category_name'],
                'date' => $post['published_at'],
                'relevance' => $relevance
            ];
        }

        return $results;
    }

    /**
     * Search store products
     */
    private function search_store_products($query, $limit = 10)
    {
        try {
            $this->db->select('p.*, c.name as category_name');
            $this->db->from('source_code_products p');
            $this->db->join('product_categories c', 'p.category_id = c.id', 'left');
            $this->db->where('p.status', 'active');
            $this->db->group_start();
            $this->db->like('p.title', $query);
            $this->db->or_like('p.description', $query);
            $this->db->or_like('p.technologies', $query);
            $this->db->group_end();
            $this->db->order_by('p.created_at', 'DESC');
            $this->db->limit($limit);

            $products = $this->db->get()->result_array();
        } catch (Exception $e) {
            log_message('error', 'Search store products error: ' . $e->getMessage());
            $products = [];
        }

        $results = [];

        foreach ($products as $product) {
            $relevance = $this->calculate_relevance($query, $product['title'] . ' ' . $product['description']);
            $results[] = [
                'type' => 'store',
                'title' => $product['title'],
                'description' => character_limiter(strip_tags($product['description']), 150),
                'url' => base_url('store/product/' . $product['slug']),
                'category' => $product['category_name'],
                'price' => $product['price'],
                'relevance' => $relevance
            ];
        }

        return $results;
    }

    /**
     * Search portfolio projects
     */
    private function search_portfolio_projects($query, $limit = 10)
    {
        try {
            $this->db->select('*');
            $this->db->from('portfolio_projects');
            $this->db->group_start();
            $this->db->like('title', $query);
            $this->db->or_like('description', $query);
            $this->db->group_end();
            $this->db->limit($limit);

            $projects = $this->db->get()->result_array();
        } catch (Exception $e) {
            log_message('error', 'Search portfolio projects error: ' . $e->getMessage());
            $projects = [];
        }

        $results = [];

        foreach ($projects as $project) {
            $relevance = $this->calculate_relevance($query, $project['title'] . ' ' . $project['description']);
            $results[] = [
                'type' => 'portfolio',
                'title' => $project['title'],
                'description' => character_limiter(strip_tags($project['description']), 150),
                'url' => base_url('portfolio#project-' . $project['id']),
                'category' => ucfirst($project['category']) . ' Project',
                'relevance' => $relevance
            ];
        }

        return $results;
    }

    /**
     * Search FAQs
     */
    private function search_faqs($query, $limit = 10)
    {
        try {
            $this->db->select('*');
            $this->db->from('faqs');
            $this->db->group_start();
            $this->db->like('question', $query);
            $this->db->or_like('answer', $query);
            $this->db->group_end();
            $this->db->limit($limit);

            $faqs = $this->db->get()->result_array();
        } catch (Exception $e) {
            log_message('error', 'Search FAQs error: ' . $e->getMessage());
            $faqs = [];
        }

        $results = [];

        foreach ($faqs as $faq) {
            $relevance = $this->calculate_relevance($query, $faq['question'] . ' ' . $faq['answer']);
            $results[] = [
                'type' => 'faq',
                'title' => $faq['question'],
                'description' => character_limiter(strip_tags($faq['answer']), 150),
                'url' => base_url('faq#faq-' . $faq['id']),
                'category' => 'FAQ',
                'relevance' => $relevance
            ];
        }

        return $results;
    }

    /**
     * Calculate relevance score for search results
     */
    private function calculate_relevance($query, $content)
    {
        $query = strtolower($query);
        $content = strtolower($content);
        
        // Simple relevance calculation
        $score = 0;
        
        // Exact phrase match gets highest score
        if (strpos($content, $query) !== false) {
            $score += 10;
        }
        
        // Individual word matches
        $query_words = explode(' ', $query);
        foreach ($query_words as $word) {
            if (strlen($word) > 2) { // Ignore very short words
                $score += substr_count($content, $word);
            }
        }
        
        return $score;
    }

    /**
     * Get search suggestions based on query
     */
    public function get_search_suggestions($query, $limit = 5)
    {
        $suggestions = [];
        
        // Get suggestions from blog post titles
        $this->db->select('title');
        $this->db->from('blog_posts');
        $this->db->where('status', 'published');
        $this->db->like('title', $query);
        $this->db->limit($limit);
        $blog_suggestions = $this->db->get()->result_array();
        
        foreach ($blog_suggestions as $suggestion) {
            $suggestions[] = $suggestion['title'];
        }
        
        // Get suggestions from product titles
        $this->db->select('title');
        $this->db->from('source_code_products');
        $this->db->where('status', 'active');
        $this->db->like('title', $query);
        $this->db->limit($limit);
        $product_suggestions = $this->db->get()->result_array();
        
        foreach ($product_suggestions as $suggestion) {
            $suggestions[] = $suggestion['title'];
        }
        
        return array_unique(array_slice($suggestions, 0, $limit));
    }

    /**
     * Get total count of search results
     */
    public function get_search_count($query)
    {
        $total = 0;
        
        // Count blog posts
        $this->db->from('blog_posts');
        $this->db->where('status', 'published');
        $this->db->group_start();
        $this->db->like('title', $query);
        $this->db->or_like('content', $query);
        $this->db->or_like('excerpt', $query);
        $this->db->group_end();
        $total += $this->db->count_all_results();
        
        // Count store products
        $this->db->from('source_code_products');
        $this->db->where('status', 'active');
        $this->db->group_start();
        $this->db->like('title', $query);
        $this->db->or_like('description', $query);
        $this->db->or_like('technologies', $query);
        $this->db->group_end();
        $total += $this->db->count_all_results();
        
        // Count portfolio projects
        $this->db->from('portfolio_projects');
        $this->db->group_start();
        $this->db->like('title', $query);
        $this->db->or_like('description', $query);
        $this->db->or_like('technologies', $query);
        $this->db->group_end();
        $total += $this->db->count_all_results();
        
        // Count FAQs
        $this->db->from('faqs');
        $this->db->group_start();
        $this->db->like('question', $query);
        $this->db->or_like('answer', $query);
        $this->db->group_end();
        $total += $this->db->count_all_results();
        
        return $total;
    }
}
