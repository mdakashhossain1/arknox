<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Store extends CI_Controller
{
    public function __construct()
    {
        parent::__construct();
        $this->load->model('Store_model');
        $this->load->library(['pagination', 'cart']);
        $this->load->helper(['url', 'text']);
    }

    public function index($page = 1)
    {
        $data['title'] = 'Source Code Store | ArKnox';
        
        // Pagination configuration
        $config['base_url'] = base_url('store/page/');
        $config['total_rows'] = $this->Store_model->get_products_count(['status' => 'active']);
        $config['per_page'] = 12;
        $config['uri_segment'] = 3;
        $config['use_page_numbers'] = TRUE;
        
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
        
        $offset = ($page - 1) * $config['per_page'];
        
        // Get products
        $data['products'] = $this->Store_model->get_all_products($config['per_page'], $offset, ['status' => 'active']);
        $data['categories'] = $this->Store_model->get_all_categories();
        $data['featured_products'] = $this->Store_model->get_featured_products(6);
        $data['pagination'] = $this->pagination->create_links();
        $data['current_page'] = $page;
        $data['total_pages'] = ceil($config['total_rows'] / $config['per_page']);
        
        $this->load->view('store/index', $data);
    }

    public function page($page = 1)
    {
        $this->index($page);
    }

    public function product($slug)
    {
        $product = $this->Store_model->get_product_by_slug($slug);
        
        if (!$product) {
            show_404();
        }
        
        $data['title'] = $product['title'] . ' | Source Code Store | ArKnox';
        $data['product'] = $product;
        $data['product_files'] = $this->Store_model->get_product_files($product['id']);
        $data['related_products'] = $this->Store_model->get_all_products(4, 0, [
            'status' => 'active',
            'category_id' => $product['category_id']
        ]);
        
        // Remove current product from related products
        $data['related_products'] = array_filter($data['related_products'], function($p) use ($product) {
            return $p['id'] != $product['id'];
        });
        
        // Check if user has purchased this product
        $data['user_purchased'] = false;
        if ($this->session->userdata('id')) {
            $purchase = $this->Store_model->verify_user_purchase(
                $this->session->userdata('id'),
                $product['id']
            );
            $data['user_purchased'] = !empty($purchase);
        }
        
        $this->load->view('store/product', $data);
    }

    public function category($slug, $page = 1)
    {
        $category = $this->Store_model->get_category_by_slug($slug);
        
        if (!$category) {
            show_404();
        }
        
        $data['title'] = $category['name'] . ' | Source Code Store | ArKnox';
        $data['category'] = $category;
        
        // Pagination configuration
        $config['base_url'] = base_url('store/category/' . $slug . '/page/');
        $config['total_rows'] = $this->Store_model->get_products_count([
            'status' => 'active',
            'category_id' => $category['id']
        ]);
        $config['per_page'] = 12;
        $config['uri_segment'] = 5;
        $config['use_page_numbers'] = TRUE;
        
        // Same pagination styling as index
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
        
        $offset = ($page - 1) * $config['per_page'];
        
        $data['products'] = $this->Store_model->get_all_products($config['per_page'], $offset, [
            'status' => 'active',
            'category_id' => $category['id']
        ]);
        $data['categories'] = $this->Store_model->get_all_categories();
        $data['pagination'] = $this->pagination->create_links();
        $data['current_page'] = $page;
        $data['total_pages'] = ceil($config['total_rows'] / $config['per_page']);
        
        $this->load->view('store/category', $data);
    }

    public function search()
    {
        $search_term = $this->input->get('q');
        $page = (int)$this->input->get('page') ?: 1;
        
        $data['title'] = 'Search Results | Source Code Store | ArKnox';
        $data['search_term'] = $search_term;
        
        if (empty($search_term)) {
            $data['products'] = [];
            $data['pagination'] = '';
            $data['total_pages'] = 0;
        } else {
            // Pagination configuration
            $config['base_url'] = base_url('store/search?q=' . urlencode($search_term) . '&page=');
            $config['total_rows'] = $this->Store_model->get_products_count([
                'status' => 'active',
                'search' => $search_term
            ]);
            $config['per_page'] = 12;
            $config['page_query_string'] = TRUE;
            $config['query_string_segment'] = 'page';
            $config['use_page_numbers'] = TRUE;
            
            // Same pagination styling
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
            
            $offset = ($page - 1) * $config['per_page'];
            
            $data['products'] = $this->Store_model->get_all_products($config['per_page'], $offset, [
                'status' => 'active',
                'search' => $search_term
            ]);
            $data['pagination'] = $this->pagination->create_links();
            $data['total_pages'] = ceil($config['total_rows'] / $config['per_page']);
        }
        
        $data['categories'] = $this->Store_model->get_all_categories();
        $data['current_page'] = $page;
        
        $this->load->view('store/search', $data);
    }

    public function add_to_cart()
    {
        $product_id = $this->input->post('product_id');
        
        if (!$product_id) {
            echo json_encode(['success' => false, 'message' => 'Invalid product']);
            return;
        }
        
        $product = $this->Store_model->get_product_by_id($product_id);
        
        if (!$product || $product['status'] != 'active') {
            echo json_encode(['success' => false, 'message' => 'Product not available']);
            return;
        }
        
        // Check if product is already in cart
        $cart_contents = $this->cart->contents();
        foreach ($cart_contents as $item) {
            if ($item['id'] == $product_id) {
                echo json_encode(['success' => false, 'message' => 'Product already in cart']);
                return;
            }
        }
        
        $price = !empty($product['discount_price']) ? $product['discount_price'] : $product['price'];
        
        $cart_data = [
            'id' => $product['id'],
            'qty' => 1,
            'price' => $price,
            'name' => $product['title'],
            'options' => [
                'slug' => $product['slug'],
                'image' => $product['featured_image'],
                'original_price' => $product['price']
            ]
        ];
        
        if ($this->cart->insert($cart_data)) {
            echo json_encode([
                'success' => true,
                'message' => 'Product added to cart',
                'cart_count' => $this->cart->total_items()
            ]);
        } else {
            echo json_encode(['success' => false, 'message' => 'Failed to add product to cart']);
        }
    }

    public function cart()
    {
        $data['title'] = 'Shopping Cart | Source Code Store | ArKnox';
        $data['cart_contents'] = $this->cart->contents();
        $data['cart_total'] = $this->cart->total();

        // Calculate 18% tax for display purposes
        $data['tax_rate'] = 18;
        $data['tax_amount'] = ($data['cart_total'] * $data['tax_rate']) / 100;
        $data['total_with_tax'] = $data['cart_total'] + $data['tax_amount'];

        $this->load->view('store/cart', $data);
    }

    public function remove_from_cart()
    {
        $rowid = $this->input->post('rowid');
        
        if ($this->cart->remove($rowid)) {
            echo json_encode([
                'success' => true,
                'message' => 'Product removed from cart',
                'cart_count' => $this->cart->total_items(),
                'cart_total' => $this->cart->total()
            ]);
        } else {
            echo json_encode(['success' => false, 'message' => 'Failed to remove product']);
        }
    }

    public function get_cart_data()
    {
        $cart_contents = $this->cart->contents();
        $cart_total = $this->cart->total();
        $cart_count = $this->cart->total_items();



        $response = [
            'success' => true,
            'cart_contents' => $cart_contents,
            'cart_total' => $cart_total,
            'cart_count' => $cart_count
        ];

        $this->output
            ->set_content_type('application/json')
            ->set_output(json_encode($response));
    }

    public function checkout()
    {
        if ($this->cart->total_items() == 0) {
            redirect('store/cart');
        }

        if (!$this->session->userdata('id')) {
            $this->session->set_flashdata('error', 'Please login to proceed with checkout');
            redirect('login');
        }

        $data['title'] = 'Checkout | Source Code Store | ArKnox';
        $data['cart_contents'] = $this->cart->contents();
        $data['cart_total'] = $this->cart->total();

        // Calculate 18% tax
        $data['tax_rate'] = 18; // 18% tax rate
        $data['tax_amount'] = ($data['cart_total'] * $data['tax_rate']) / 100;
        $data['total_with_tax'] = $data['cart_total'] + $data['tax_amount'];

        $this->load->view('store/checkout', $data);
    }

    public function debug_cart()
    {
        if (ENVIRONMENT !== 'development') {
            show_404();
        }

        echo "<h3>Cart Debug Information</h3>";
        echo "<p><strong>Cart Contents:</strong></p>";
        echo "<pre>" . print_r($this->cart->contents(), true) . "</pre>";
        echo "<p><strong>Cart Total:</strong> " . $this->cart->total() . "</p>";
        echo "<p><strong>Cart Count:</strong> " . $this->cart->total_items() . "</p>";
        echo "<p><strong>Session Data:</strong></p>";
        echo "<pre>" . print_r($this->session->userdata(), true) . "</pre>";
    }
}
