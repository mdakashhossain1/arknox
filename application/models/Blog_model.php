<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Blog_model extends CI_Model
{
    // ==================== BLOG POSTS ====================

    public function get_all_posts($limit = null, $offset = null, $status = null)
    {
        $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug,
                          COALESCE(u.username, a.username) as author_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
        $this->db->join('users u', 'bp.author_id = u.id', 'left');
        $this->db->join('admins a', 'bp.author_id = a.id', 'left');

        if ($status) {
            $this->db->where('bp.status', $status);
        }

        $this->db->order_by('bp.created_at', 'DESC');

        if ($limit && $offset !== null) {
            $this->db->limit($limit, $offset);
        }

        $query = $this->db->get();
        $posts = $query->result_array();

        // Get tags for each post
        foreach ($posts as &$post) {
            $post['tags'] = $this->get_post_tags($post['id']);
        }

        return $posts;
    }

    public function get_post_by_id($id)
    {
        $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug,
                          COALESCE(u.username, a.username) as author_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
        $this->db->join('users u', 'bp.author_id = u.id', 'left');
        $this->db->join('admins a', 'bp.author_id = a.id', 'left');
        $this->db->where('bp.id', $id);

        $query = $this->db->get();
        $post = $query->row_array();

        if ($post) {
            $post['tags'] = $this->get_post_tags($post['id']);
        }

        return $post;
    }

    public function get_post_by_slug($slug)
    {
        $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug,
                          COALESCE(u.username, a.username) as author_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
        $this->db->join('users u', 'bp.author_id = u.id', 'left');
        $this->db->join('admins a', 'bp.author_id = a.id', 'left');
        $this->db->where('bp.slug', $slug);

        $query = $this->db->get();
        $post = $query->row_array();

        if ($post) {
            $post['tags'] = $this->get_post_tags($post['id']);
        }

        return $post;
    }

    public function create_post($data)
    {
        // Generate slug if not provided
        if (empty($data['slug'])) {
            $data['slug'] = $this->generate_slug($data['title']);
        }

        // Set published_at if status is published
        if ($data['status'] == 'published' && empty($data['published_at'])) {
            $data['published_at'] = date('Y-m-d H:i:s');
        }

        $this->db->insert('blog_posts', $data);
        return $this->db->insert_id();
    }

    public function update_post($id, $data)
    {
        try {
            // Set published_at if status changed to published
            if (isset($data['status']) && $data['status'] == 'published') {
                $current_post = $this->get_post_by_id($id);
                if ($current_post && $current_post['status'] != 'published') {
                    $data['published_at'] = date('Y-m-d H:i:s');
                }
            }

            $this->db->where('id', $id);
            $result = $this->db->update('blog_posts', $data);

            if (!$result) {
                $error = $this->db->error();
                log_message('error', 'Blog_model update_post failed: ' . json_encode($error));
                return false;
            }

            return $this->db->affected_rows() > 0;
        } catch (Exception $e) {
            log_message('error', 'Blog_model update_post exception: ' . $e->getMessage());
            return false;
        }
    }

    public function delete_post($id)
    {
        // Delete post tags first
        $this->db->where('post_id', $id);
        $this->db->delete('blog_post_tags');

        // Delete the post
        $this->db->where('id', $id);
        return $this->db->delete('blog_posts');
    }

    public function increment_views($id)
    {
        $this->db->where('id', $id);
        $this->db->set('views', 'views + 1', FALSE);
        return $this->db->update('blog_posts');
    }

    // ==================== CATEGORIES ====================

    public function get_all_categories()
    {
        $this->db->order_by('name', 'ASC');
        $query = $this->db->get('blog_categories');
        return $query->result_array();
    }

    public function get_category_by_id($id)
    {
        $this->db->where('id', $id);
        $query = $this->db->get('blog_categories');
        return $query->row_array();
    }

    public function get_category_by_slug($slug)
    {
        $this->db->where('slug', $slug);
        $query = $this->db->get('blog_categories');
        return $query->row_array();
    }

    public function create_category($data)
    {
        if (empty($data['slug'])) {
            $data['slug'] = $this->generate_slug($data['name']);
        }

        return $this->db->insert('blog_categories', $data);
    }

    public function update_category($id, $data)
    {
        $this->db->where('id', $id);
        return $this->db->update('blog_categories', $data);
    }

    public function delete_category($id)
    {
        $this->db->where('id', $id);
        return $this->db->delete('blog_categories');
    }

    // ==================== TAGS ====================

    public function get_all_tags()
    {
        $this->db->order_by('name', 'ASC');
        $query = $this->db->get('blog_tags');
        return $query->result_array();
    }

    public function get_tag_by_id($id)
    {
        $this->db->where('id', $id);
        $query = $this->db->get('blog_tags');
        return $query->row_array();
    }

    public function get_tag_by_slug($slug)
    {
        $this->db->where('slug', $slug);
        $query = $this->db->get('blog_tags');
        return $query->row_array();
    }

    public function create_tag($data)
    {
        if (empty($data['slug'])) {
            $data['slug'] = $this->generate_slug($data['name']);
        }

        return $this->db->insert('blog_tags', $data);
    }

    public function update_tag($id, $data)
    {
        $this->db->where('id', $id);
        return $this->db->update('blog_tags', $data);
    }

    public function delete_tag($id)
    {
        // Delete post-tag relationships first
        $this->db->where('tag_id', $id);
        $this->db->delete('blog_post_tags');

        // Delete the tag
        $this->db->where('id', $id);
        return $this->db->delete('blog_tags');
    }

    // ==================== POST TAGS ====================

    public function get_post_tags($post_id)
    {
        $this->db->select('bt.*');
        $this->db->from('blog_post_tags bpt');
        $this->db->join('blog_tags bt', 'bpt.tag_id = bt.id');
        $this->db->where('bpt.post_id', $post_id);
        $this->db->order_by('bt.name', 'ASC');

        $query = $this->db->get();
        return $query->result_array();
    }

    public function add_post_tags($post_id, $tag_ids)
    {
        // Remove existing tags first
        $this->db->where('post_id', $post_id);
        $this->db->delete('blog_post_tags');

        // Add new tags
        if (!empty($tag_ids)) {
            foreach ($tag_ids as $tag_id) {
                $this->db->insert('blog_post_tags', [
                    'post_id' => $post_id,
                    'tag_id' => $tag_id
                ]);
            }
        }

        return true;
    }

    // ==================== UTILITY FUNCTIONS ====================

    public function generate_slug($text)
    {
        $slug = strtolower(trim(preg_replace('/[^A-Za-z0-9-]+/', '-', $text)));
        $slug = trim($slug, '-');

        // Check if slug exists and make it unique
        $original_slug = $slug;
        $counter = 1;

        while ($this->slug_exists($slug)) {
            $slug = $original_slug . '-' . $counter;
            $counter++;
        }

        return $slug;
    }

    private function slug_exists($slug)
    {
        // Check in posts
        $this->db->where('slug', $slug);
        $posts = $this->db->get('blog_posts')->num_rows();

        // Check in categories
        $this->db->where('slug', $slug);
        $categories = $this->db->get('blog_categories')->num_rows();

        // Check in tags
        $this->db->where('slug', $slug);
        $tags = $this->db->get('blog_tags')->num_rows();

        return ($posts > 0 || $categories > 0 || $tags > 0);
    }

    public function get_posts_by_category($category_slug, $limit = null, $offset = null)
    {
        $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug,
                          COALESCE(u.username, a.username) as author_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id');
        $this->db->join('users u', 'bp.author_id = u.id', 'left');
        $this->db->join('admins a', 'bp.author_id = a.id', 'left');
        $this->db->where('bc.slug', $category_slug);
        $this->db->where('bp.status', 'published');
        $this->db->order_by('bp.published_at', 'DESC');

        if ($limit && $offset !== null) {
            $this->db->limit($limit, $offset);
        }

        $query = $this->db->get();
        $posts = $query->result_array();

        foreach ($posts as &$post) {
            $post['tags'] = $this->get_post_tags($post['id']);
        }

        return $posts;
    }

    public function get_posts_by_tag($tag_slug, $limit = null, $offset = null)
    {
        $this->db->select('bp.*, bc.name as category_name, bc.slug as category_slug,
                          COALESCE(u.username, a.username) as author_name');
        $this->db->from('blog_posts bp');
        $this->db->join('blog_post_tags bpt', 'bp.id = bpt.post_id');
        $this->db->join('blog_tags bt', 'bpt.tag_id = bt.id');
        $this->db->join('blog_categories bc', 'bp.category_id = bc.id', 'left');
        $this->db->join('users u', 'bp.author_id = u.id', 'left');
        $this->db->join('admins a', 'bp.author_id = a.id', 'left');
        $this->db->where('bt.slug', $tag_slug);
        $this->db->where('bp.status', 'published');
        $this->db->order_by('bp.published_at', 'DESC');

        if ($limit && $offset !== null) {
            $this->db->limit($limit, $offset);
        }

        $query = $this->db->get();
        $posts = $query->result_array();

        foreach ($posts as &$post) {
            $post['tags'] = $this->get_post_tags($post['id']);
        }

        return $posts;
    }

    public function get_posts_count($status = null)
    {
        if ($status) {
            $this->db->where('status', $status);
        }
        return $this->db->count_all_results('blog_posts');
    }
}
