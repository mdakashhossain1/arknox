<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Store_model extends CI_Model
{
    public function __construct()
    {
        parent::__construct();
        $this->load->database();
    }

    // ==================== PRODUCT CATEGORIES ====================

    public function get_all_categories($status = 'active')
    {
        if ($status) {
            $this->db->where('status', $status);
        }
        $this->db->order_by('name', 'ASC');
        return $this->db->get('product_categories')->result_array();
    }

    public function get_category_by_id($id)
    {
        return $this->db->get_where('product_categories', ['id' => $id])->row_array();
    }

    public function get_category_by_slug($slug)
    {
        return $this->db->get_where('product_categories', ['slug' => $slug])->row_array();
    }

    public function create_category($data)
    {
        // Generate slug if not provided
        if (empty($data['slug'])) {
            $data['slug'] = $this->generate_category_slug($data['name']);
        }

        $data['created_at'] = date('Y-m-d H:i:s');
        return $this->db->insert('product_categories', $data);
    }

    public function update_category($id, $data)
    {
        $data['updated_at'] = date('Y-m-d H:i:s');
        $this->db->where('id', $id);
        return $this->db->update('product_categories', $data);
    }

    public function delete_category($id)
    {
        return $this->db->delete('product_categories', ['id' => $id]);
    }

    // ==================== PRODUCTS ====================

    public function get_all_products($limit = null, $offset = 0, $filters = [])
    {
        $this->db->select('p.*, c.name as category_name');
        $this->db->from('source_code_products p');
        $this->db->join('product_categories c', 'p.category_id = c.id', 'left');

        // Apply filters
        if (!empty($filters['status'])) {
            $this->db->where('p.status', $filters['status']);
        }

        if (!empty($filters['category_id'])) {
            $this->db->where('p.category_id', $filters['category_id']);
        }

        if (!empty($filters['featured'])) {
            $this->db->where('p.featured', 1);
        }

        if (!empty($filters['search'])) {
            $this->db->group_start();
            $this->db->like('p.title', $filters['search']);
            $this->db->or_like('p.description', $filters['search']);
            $this->db->or_like('p.technologies', $filters['search']);
            $this->db->group_end();
        }

        $this->db->order_by('p.created_at', 'DESC');

        if ($limit) {
            $this->db->limit($limit, $offset);
        }

        return $this->db->get()->result_array();
    }

    public function get_products_count($filters = [])
    {
        $this->db->from('source_code_products p');

        // Apply same filters as get_all_products
        if (!empty($filters['status'])) {
            $this->db->where('p.status', $filters['status']);
        }

        if (!empty($filters['category_id'])) {
            $this->db->where('p.category_id', $filters['category_id']);
        }

        if (!empty($filters['featured'])) {
            $this->db->where('p.featured', 1);
        }

        if (!empty($filters['search'])) {
            $this->db->group_start();
            $this->db->like('p.title', $filters['search']);
            $this->db->or_like('p.description', $filters['search']);
            $this->db->or_like('p.technologies', $filters['search']);
            $this->db->group_end();
        }

        return $this->db->count_all_results();
    }

    public function get_product_by_id($id)
    {
        $this->db->select('p.*, c.name as category_name');
        $this->db->from('source_code_products p');
        $this->db->join('product_categories c', 'p.category_id = c.id', 'left');
        $this->db->where('p.id', $id);
        return $this->db->get()->row_array();
    }

    public function get_product_by_slug($slug)
    {
        $this->db->select('p.*, c.name as category_name');
        $this->db->from('source_code_products p');
        $this->db->join('product_categories c', 'p.category_id = c.id', 'left');
        $this->db->where('p.slug', $slug);
        $this->db->where('p.status', 'active');
        return $this->db->get()->row_array();
    }

    public function create_product($data)
    {
        $data['created_at'] = date('Y-m-d H:i:s');
        $this->db->insert('source_code_products', $data);
        return $this->db->insert_id();
    }

    public function update_product($id, $data)
    {
        try {
            $data['updated_at'] = date('Y-m-d H:i:s');
            $this->db->where('id', $id);
            $result = $this->db->update('source_code_products', $data);

            if (!$result) {
                $error = $this->db->error();
                log_message('error', 'Store_model update_product failed: ' . json_encode($error));
                return false;
            }

            return $this->db->affected_rows() > 0;
        } catch (Exception $e) {
            log_message('error', 'Store_model update_product exception: ' . $e->getMessage());
            return false;
        }
    }

    public function delete_product($id)
    {
        return $this->db->delete('source_code_products', ['id' => $id]);
    }

    public function increment_downloads($product_id)
    {
        $this->db->set('downloads_count', 'downloads_count + 1', FALSE);
        $this->db->where('id', $product_id);
        return $this->db->update('source_code_products');
    }

    // ==================== PRODUCT FILES ====================

    public function get_product_files($product_id)
    {
        $this->db->where('product_id', $product_id);
        $this->db->order_by('file_type', 'ASC');
        return $this->db->get('product_files')->result_array();
    }

    public function get_file_by_id($file_id)
    {
        return $this->db->get_where('product_files', ['id' => $file_id])->row_array();
    }

    public function add_product_file($data)
    {
        $data['created_at'] = date('Y-m-d H:i:s');
        return $this->db->insert('product_files', $data);
    }

    /**
     * Add product file from URL
     */
    public function add_product_file_from_url($product_id, $url, $original_name, $file_type = 'source_code')
    {
        // Validate URL
        if (!filter_var($url, FILTER_VALIDATE_URL)) {
            return false;
        }

        $data = [
            'product_id' => $product_id,
            'storage_type' => 'url',
            'external_url' => $url,
            'original_name' => $original_name,
            'file_type' => $file_type,
            'created_at' => date('Y-m-d H:i:s')
        ];

        // Try to get file size from URL headers (optional)
        $file_size = $this->get_remote_file_size($url);
        if ($file_size !== false) {
            $data['file_size'] = $file_size;
        }

        return $this->db->insert('product_files', $data);
    }

    /**
     * Get remote file size from URL
     */
    private function get_remote_file_size($url)
    {
        try {
            $headers = get_headers($url, 1);
            if (isset($headers['Content-Length'])) {
                return is_array($headers['Content-Length'])
                    ? end($headers['Content-Length'])
                    : $headers['Content-Length'];
            }
        } catch (Exception $e) {
            // Ignore errors, file size is optional
        }
        return false;
    }

    /**
     * Convert sharing URLs to direct download URLs
     */
    public function get_direct_download_url($url)
    {
        // Handle Google Drive URLs
        if (strpos($url, 'drive.google.com') !== false) {
            // Extract file ID from various Google Drive URL formats
            $file_id = null;

            // Format: https://drive.google.com/file/d/FILE_ID/view?usp=sharing
            if (preg_match('/\/file\/d\/([a-zA-Z0-9-_]+)/', $url, $matches)) {
                $file_id = $matches[1];
            }
            // Format: https://drive.google.com/open?id=FILE_ID
            elseif (preg_match('/[?&]id=([a-zA-Z0-9-_]+)/', $url, $matches)) {
                $file_id = $matches[1];
            }

            if ($file_id) {
                // Convert to direct download URL
                return "https://drive.google.com/uc?export=download&id=" . $file_id;
            }
        }

        // Handle Dropbox URLs
        if (strpos($url, 'dropbox.com') !== false) {
            // Convert Dropbox sharing URL to direct download
            return str_replace('?dl=0', '?dl=1', $url);
        }

        // Handle OneDrive URLs
        if (strpos($url, '1drv.ms') !== false || strpos($url, 'onedrive.live.com') !== false) {
            // OneDrive direct download requires replacing 'view' with 'download'
            return str_replace('/view?', '/download?', $url);
        }

        // For other URLs, return as-is
        return $url;
    }

    /**
     * Get product files with enhanced information
     */
    public function get_product_files_enhanced($product_id)
    {
        $this->db->where('product_id', $product_id);
        $this->db->order_by('storage_type', 'ASC');
        $this->db->order_by('file_type', 'ASC');
        return $this->db->get('product_files')->result_array();
    }

    /**
     * Validate file data before insertion
     */
    public function validate_file_data($data)
    {
        $errors = [];

        // Check required fields
        if (empty($data['product_id'])) {
            $errors[] = 'Product ID is required';
        }

        if (empty($data['original_name'])) {
            $errors[] = 'Original name is required';
        }

        if (empty($data['storage_type'])) {
            $errors[] = 'Storage type is required';
        }

        // Validate based on storage type
        if ($data['storage_type'] === 'upload') {
            if (empty($data['file_name']) || empty($data['file_path'])) {
                $errors[] = 'File name and path are required for uploaded files';
            }
        } elseif ($data['storage_type'] === 'url') {
            if (empty($data['external_url'])) {
                $errors[] = 'External URL is required for URL-based files';
            } elseif (!filter_var($data['external_url'], FILTER_VALIDATE_URL)) {
                $errors[] = 'Invalid URL format';
            }
        }

        return $errors;
    }

    public function delete_product_file($file_id)
    {
        // Get file info before deletion for cleanup
        $file = $this->get_file_by_id($file_id);

        if ($file && $file['storage_type'] === 'upload' && !empty($file['file_path'])) {
            // Delete physical file if it exists
            $full_path = './' . $file['file_path'];
            if (file_exists($full_path)) {
                unlink($full_path);
            }

            // If it's a ZIP archive and was extracted, clean up extracted files
            if ($file['is_zip_archive'] && !empty($file['zip_extracted_path'])) {
                $this->cleanup_extracted_zip($file['zip_extracted_path']);
            }
        }

        return $this->db->delete('product_files', ['id' => $file_id]);
    }

    /**
     * Clean up extracted ZIP files
     */
    private function cleanup_extracted_zip($extracted_path)
    {
        if (is_dir($extracted_path)) {
            $this->delete_directory($extracted_path);
        }
    }

    /**
     * Recursively delete directory
     */
    private function delete_directory($dir)
    {
        if (!is_dir($dir)) {
            return false;
        }

        $files = array_diff(scandir($dir), ['.', '..']);
        foreach ($files as $file) {
            $path = $dir . DIRECTORY_SEPARATOR . $file;
            is_dir($path) ? $this->delete_directory($path) : unlink($path);
        }
        return rmdir($dir);
    }

    // ==================== ORDERS ====================

    public function create_order($data)
    {
        $data['created_at'] = date('Y-m-d H:i:s');
        $data['order_number'] = $this->generate_order_number();
        $this->db->insert('store_orders', $data);
        return $this->db->insert_id();
    }

    public function get_order_by_id($order_id)
    {
        $this->db->select('o.*, p.title as product_title, p.slug as product_slug, u.first_name, u.last_name, u.email, u.phone');
        $this->db->from('store_orders o');
        $this->db->join('source_code_products p', 'o.product_id = p.id', 'left');
        $this->db->join('users u', 'o.user_id = u.id', 'left');
        $this->db->where('o.id', $order_id);
        return $this->db->get()->row_array();
    }

    public function get_user_orders($user_id, $limit = null)
    {
        $this->db->select('o.*, p.title as product_title, p.slug as product_slug, p.featured_image');
        $this->db->from('store_orders o');
        $this->db->join('source_code_products p', 'o.product_id = p.id', 'left');
        $this->db->where('o.user_id', $user_id);
        $this->db->where('o.payment_status', 'completed');
        $this->db->order_by('o.created_at', 'DESC');

        if ($limit) {
            $this->db->limit($limit);
        }

        return $this->db->get()->result_array();
    }

    public function update_order($order_id, $data)
    {
        $data['updated_at'] = date('Y-m-d H:i:s');
        $this->db->where('id', $order_id);
        return $this->db->update('store_orders', $data);
    }

    public function verify_user_purchase($user_id, $product_id)
    {
        $this->db->where('user_id', $user_id);
        $this->db->where('product_id', $product_id);
        $this->db->where('payment_status', 'completed');
        return $this->db->get('store_orders')->row_array();
    }

    // ==================== DOWNLOADS ====================

    public function log_download($data)
    {
        $data['downloaded_at'] = date('Y-m-d H:i:s');
        return $this->db->insert('product_downloads', $data);
    }

    public function get_download_history($user_id, $product_id = null)
    {
        $this->db->select('d.*, p.title as product_title, f.original_name as file_name');
        $this->db->from('product_downloads d');
        $this->db->join('source_code_products p', 'd.product_id = p.id', 'left');
        $this->db->join('product_files f', 'd.file_id = f.id', 'left');
        $this->db->where('d.user_id', $user_id);

        if ($product_id) {
            $this->db->where('d.product_id', $product_id);
        }

        $this->db->order_by('d.downloaded_at', 'DESC');
        return $this->db->get()->result_array();
    }

    // ==================== UTILITY METHODS ====================

    private function generate_order_number()
    {
        return 'ORD-' . date('Ymd') . '-' . strtoupper(substr(uniqid(), -6));
    }

    public function generate_slug($title)
    {
        $slug = url_title($title, 'dash', TRUE);

        // Check if slug exists
        $count = 1;
        $original_slug = $slug;

        while ($this->slug_exists($slug)) {
            $slug = $original_slug . '-' . $count;
            $count++;
        }

        return $slug;
    }

    public function generate_category_slug($name)
    {
        $slug = url_title($name, 'dash', TRUE);

        // Check if slug exists in categories table
        $count = 1;
        $original_slug = $slug;

        while ($this->category_slug_exists($slug)) {
            $slug = $original_slug . '-' . $count;
            $count++;
        }

        return $slug;
    }

    private function slug_exists($slug, $table = 'source_code_products')
    {
        return $this->db->get_where($table, ['slug' => $slug])->num_rows() > 0;
    }

    private function category_slug_exists($slug)
    {
        return $this->db->get_where('product_categories', ['slug' => $slug])->num_rows() > 0;
    }

    public function get_featured_products($limit = 6)
    {
        return $this->get_all_products($limit, 0, ['status' => 'active', 'featured' => true]);
    }

    /**
     * Get all orders
     */
    public function get_all_orders()
    {
        $this->db->select('so.*, scp.title as product_title, pc.name as category_name, u.first_name as customer_name, u.email as customer_email');
        $this->db->from('store_orders so');
        $this->db->join('source_code_products scp', 'so.product_id = scp.id', 'left');
        $this->db->join('product_categories pc', 'scp.category_id = pc.id', 'left');
        $this->db->join('users u', 'so.user_id = u.id', 'left');
        $this->db->order_by('so.created_at', 'DESC');
        return $this->db->get()->result_array();
    }

    public function get_latest_products($limit = 8)
    {
        return $this->get_all_products($limit, 0, ['status' => 'active']);
    }

    /**
     * Get user purchase statistics
     *
     * @param int $user_id User ID
     * @return array Purchase statistics
     */
    public function get_user_purchase_stats($user_id)
    {
        // Get total orders count
        $this->db->where('user_id', $user_id);
        $total_orders = $this->db->count_all_results('store_orders');

        // Get completed orders count
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'completed');
        $completed_orders = $this->db->count_all_results('store_orders');

        // Get total amount spent
        $this->db->select_sum('total_amount');
        $this->db->where('user_id', $user_id);
        $this->db->where('payment_status', 'completed');
        $query = $this->db->get('store_orders');
        $total_spent = $query->row()->total_amount ?? 0;

        // Get total downloads
        $this->db->where('user_id', $user_id);
        $total_downloads = $this->db->count_all_results('product_downloads');

        // Get favorite category (most purchased category)
        $this->db->select('pc.name as category_name, COUNT(*) as purchase_count');
        $this->db->from('store_orders so');
        $this->db->join('source_code_products scp', 'so.product_id = scp.id', 'left');
        $this->db->join('product_categories pc', 'scp.category_id = pc.id', 'left');
        $this->db->where('so.user_id', $user_id);
        $this->db->where('so.payment_status', 'completed');
        $this->db->where('pc.name IS NOT NULL');
        $this->db->group_by('pc.id');
        $this->db->order_by('purchase_count', 'DESC');
        $this->db->limit(1);
        $favorite_query = $this->db->get();
        $favorite_category = $favorite_query->num_rows() > 0 ? $favorite_query->row()->category_name : 'None';

        return [
            'total_orders' => $total_orders,
            'completed_orders' => $completed_orders,
            'total_spent' => $total_spent,
            'total_downloads' => $total_downloads,
            'favorite_category' => $favorite_category
        ];
    }

    /**
     * Get user recent activity (orders and downloads)
     *
     * @param int $user_id User ID
     * @param int $limit Limit number of activities
     * @return array Recent activities
     */
    public function get_user_recent_activity($user_id, $limit = 10)
    {
        $activities = [];

        // Get recent orders
        $this->db->select('o.id, o.created_at, o.payment_status, p.title as product_title, "order" as activity_type');
        $this->db->from('store_orders o');
        $this->db->join('source_code_products p', 'o.product_id = p.id', 'left');
        $this->db->where('o.user_id', $user_id);
        $this->db->order_by('o.created_at', 'DESC');
        $this->db->limit($limit);
        $orders = $this->db->get()->result_array();

        foreach ($orders as $order) {
            $activities[] = [
                'id' => $order['id'],
                'type' => 'order',
                'title' => 'Ordered: ' . $order['product_title'],
                'status' => $order['payment_status'],
                'created_at' => $order['created_at'],
                'date' => $order['created_at'], // For view compatibility
                'icon' => 'fas fa-shopping-cart'
            ];
        }

        // Get recent downloads
        $this->db->select('d.id, d.downloaded_at, p.title as product_title, f.original_name as file_name, "download" as activity_type');
        $this->db->from('product_downloads d');
        $this->db->join('source_code_products p', 'd.product_id = p.id', 'left');
        $this->db->join('product_files f', 'd.file_id = f.id', 'left');
        $this->db->where('d.user_id', $user_id);
        $this->db->order_by('d.downloaded_at', 'DESC');
        $this->db->limit($limit);
        $downloads = $this->db->get()->result_array();

        foreach ($downloads as $download) {
            $activities[] = [
                'id' => $download['id'],
                'type' => 'download',
                'title' => 'Downloaded: ' . $download['file_name'] . ' from ' . $download['product_title'],
                'status' => 'completed',
                'created_at' => $download['downloaded_at'],
                'date' => $download['downloaded_at'], // For view compatibility
                'icon' => 'fas fa-download'
            ];
        }

        // Sort all activities by date
        usort($activities, function($a, $b) {
            return strtotime($b['created_at']) - strtotime($a['created_at']);
        });

        // Return limited results
        return array_slice($activities, 0, $limit);
    }

    public function get_category_products($category_slug, $limit = null, $offset = 0)
    {
        $category = $this->get_category_by_slug($category_slug);
        if (!$category) {
            return [];
        }

        return $this->get_all_products($limit, $offset, [
            'status' => 'active',
            'category_id' => $category['id']
        ]);
    }
}
