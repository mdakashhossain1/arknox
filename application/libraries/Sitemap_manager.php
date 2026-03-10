<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Sitemap Manager Library
 * Handles automatic sitemap.xml management for blog posts
 */
class Sitemap_manager
{
    protected $CI;
    protected $sitemap_path;
    protected $base_url = 'https://arknox.in';

    public function __construct()
    {
        $this->CI =& get_instance();
        $this->sitemap_path = FCPATH . 'sitemap.xml';
    }

    /**
     * Add a blog post to the sitemap
     */
    public function add_blog_post($post_data)
    {
        if (!$this->is_published($post_data)) {
            return false;
        }

        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        // Check if URL already exists
        $blog_url = $this->base_url . '/blog/post/' . $post_data['slug'];
        if (strpos($sitemap_content, $blog_url) !== false) {
            return true; // Already exists
        }

        // Create new URL entry
        $new_url_entry = $this->create_url_entry(
            $blog_url,
            $post_data['updated_at'] ?? $post_data['created_at'],
            '0.70'
        );

        // Insert before closing </urlset> tag
        $sitemap_content = str_replace('</urlset>', $new_url_entry . '</urlset>', $sitemap_content);

        return $this->save_sitemap($sitemap_content);
    }

    /**
     * Remove a blog post from the sitemap
     */
    public function remove_blog_post($post_data)
    {
        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        $blog_url = $this->base_url . '/blog/post/' . $post_data['slug'];
        
        // Find and remove the URL entry
        $pattern = '/<url>\s*<loc>' . preg_quote($blog_url, '/') . '<\/loc>.*?<\/url>\s*/s';
        $sitemap_content = preg_replace($pattern, '', $sitemap_content);

        return $this->save_sitemap($sitemap_content);
    }

    /**
     * Update a blog post in the sitemap (handles status changes)
     */
    public function update_blog_post($old_post_data, $new_post_data)
    {
        // If status changed from published to unpublished, remove from sitemap
        if ($this->is_published($old_post_data) && !$this->is_published($new_post_data)) {
            return $this->remove_blog_post($old_post_data);
        }
        
        // If status changed from unpublished to published, add to sitemap
        if (!$this->is_published($old_post_data) && $this->is_published($new_post_data)) {
            return $this->add_blog_post($new_post_data);
        }
        
        // If both are published, update the entry
        if ($this->is_published($old_post_data) && $this->is_published($new_post_data)) {
            // Remove old entry and add new one (in case slug changed)
            $this->remove_blog_post($old_post_data);
            return $this->add_blog_post($new_post_data);
        }

        return true;
    }

    /**
     * Regenerate sitemap with all published blog posts
     */
    public function regenerate_blog_posts()
    {
        $this->CI->load->model('Blog_model');
        $published_posts = $this->CI->Blog_model->get_all_posts(null, null, 'published');

        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        // Remove all existing blog post URLs
        $pattern = '/<url>\s*<loc>' . preg_quote($this->base_url . '/blog/post/', '/') . '.*?<\/url>\s*/s';
        $sitemap_content = preg_replace($pattern, '', $sitemap_content);

        // Add all published posts
        foreach ($published_posts as $post) {
            $blog_url = $this->base_url . '/blog/post/' . $post['slug'];
            $new_url_entry = $this->create_url_entry(
                $blog_url,
                $post['updated_at'] ?? $post['created_at'],
                '0.70'
            );
            $sitemap_content = str_replace('</urlset>', $new_url_entry . '</urlset>', $sitemap_content);
        }

        return $this->save_sitemap($sitemap_content);
    }

    // ==================== PRODUCT SITEMAP METHODS ====================

    /**
     * Add a product to the sitemap
     */
    public function add_product($product_data)
    {
        if (!$this->is_product_active($product_data)) {
            return false;
        }

        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        // Check if URL already exists
        $product_url = $this->base_url . '/store/product/' . $product_data['slug'];
        if (strpos($sitemap_content, $product_url) !== false) {
            return true; // Already exists
        }

        // Create new URL entry with safe timestamp handling
        $lastmod = $product_data['updated_at'] ?? $product_data['created_at'] ?? date('Y-m-d H:i:s');
        $new_url_entry = $this->create_url_entry(
            $product_url,
            $lastmod,
            '0.80'
        );

        // Insert before closing </urlset> tag
        $sitemap_content = str_replace('</urlset>', $new_url_entry . '</urlset>', $sitemap_content);

        return $this->save_sitemap($sitemap_content);
    }

    /**
     * Remove a product from the sitemap
     */
    public function remove_product($product_data)
    {
        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        $product_url = $this->base_url . '/store/product/' . $product_data['slug'];

        // Find and remove the URL entry
        $pattern = '/<url>\s*<loc>' . preg_quote($product_url, '/') . '<\/loc>.*?<\/url>\s*/s';
        $sitemap_content = preg_replace($pattern, '', $sitemap_content);

        return $this->save_sitemap($sitemap_content);
    }

    /**
     * Update a product in the sitemap (handles status changes)
     */
    public function update_product($old_product_data, $new_product_data)
    {
        // If status changed from active to inactive, remove from sitemap
        if ($this->is_product_active($old_product_data) && !$this->is_product_active($new_product_data)) {
            return $this->remove_product($old_product_data);
        }

        // If status changed from inactive to active, add to sitemap
        if (!$this->is_product_active($old_product_data) && $this->is_product_active($new_product_data)) {
            return $this->add_product($new_product_data);
        }

        // If both are active, update the entry
        if ($this->is_product_active($old_product_data) && $this->is_product_active($new_product_data)) {
            // Remove old entry and add new one (in case slug changed)
            $this->remove_product($old_product_data);
            return $this->add_product($new_product_data);
        }

        return true;
    }

    /**
     * Regenerate sitemap with all active products
     */
    public function regenerate_products()
    {
        $this->CI->load->model('Store_model');
        $active_products = $this->CI->Store_model->get_all_products(null, 0, ['status' => 'active']);

        $sitemap_content = $this->load_sitemap();
        if (!$sitemap_content) {
            return false;
        }

        // Remove all existing product URLs
        $pattern = '/<url>\s*<loc>' . preg_quote($this->base_url . '/store/product/', '/') . '.*?<\/url>\s*/s';
        $sitemap_content = preg_replace($pattern, '', $sitemap_content);

        // Add all active products
        foreach ($active_products as $product) {
            $product_url = $this->base_url . '/store/product/' . $product['slug'];
            $new_url_entry = $this->create_url_entry(
                $product_url,
                $product['updated_at'] ?? $product['created_at'],
                '0.80'
            );
            $sitemap_content = str_replace('</urlset>', $new_url_entry . '</urlset>', $sitemap_content);
        }

        return $this->save_sitemap($sitemap_content);
    }

    /**
     * Check if post is published
     */
    private function is_published($post_data)
    {
        return isset($post_data['status']) && $post_data['status'] === 'published';
    }

    /**
     * Check if product is active
     */
    private function is_product_active($product_data)
    {
        return isset($product_data['status']) && $product_data['status'] === 'active';
    }

    /**
     * Load sitemap content from file
     */
    private function load_sitemap()
    {
        if (!file_exists($this->sitemap_path)) {
            return false;
        }
        return file_get_contents($this->sitemap_path);
    }

    /**
     * Save sitemap content to file
     */
    private function save_sitemap($content)
    {
        return file_put_contents($this->sitemap_path, $content) !== false;
    }

    /**
     * Create a URL entry for the sitemap
     */
    private function create_url_entry($url, $lastmod, $priority)
    {
        // Handle null or empty lastmod gracefully
        if (empty($lastmod)) {
            $lastmod = date('Y-m-d H:i:s');
        }

        // Convert to timestamp safely
        $timestamp = strtotime($lastmod);
        if ($timestamp === false) {
            $timestamp = time(); // Use current time if parsing fails
        }

        $lastmod_formatted = date('c', $timestamp);

        return "<url>\n" .
               "<loc>{$url}</loc>\n" .
               "<lastmod>{$lastmod_formatted}</lastmod>\n" .
               "<priority>{$priority}</priority>\n" .
               "</url>\n";
    }
}
