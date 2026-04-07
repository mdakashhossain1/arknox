<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class ImageController extends CI_Controller {

    public function __construct() {
        parent::__construct();
        if (!$this->session->userdata('logged_in') || $this->session->userdata('user_role') != 'admin') {
            redirect('login');
        }
        $this->load->model('Image_model');
        $this->load->helper(['url', 'layout']);
        $this->load->database();
        $this->load->library('upload');
    }

    private function _render_admin($view, $data = array())
    {
        if (!isset($data['title'])) {
            $data['title'] = 'Admin Panel | ARknox';
        }

        clear_sections();
        $content = $this->load->view($view, $data, true);

        $layout_data = array_merge($data, array(
            'content' => get_content() ?: $content,
            'additional_css' => get_css(),
            'additional_js' => get_js(),
        ));

        $this->load->view('admin/master_layout', $layout_data);
    }

    public function upload_image() {
        $data['title'] = 'Home Banner';
        $data['images'] = $this->Image_model->get_images();
        $this->_render_admin('admin/upload_banner', $data);
    }

    // Serves the upload form partial for htmx hx-trigger="load"
    public function upload_form() {
        $this->load->view('admin/partials/banner_upload_form');
    }

    public function save_image() {
        $config['upload_path'] = './uploads/';
        $config['allowed_types'] = 'jpg|jpeg|png|gif';
        $config['max_size'] = 2048;
        $config['file_name'] = uniqid() . '_' . $_FILES['image']['name'];

        $this->upload->initialize($config);

        if ($this->upload->do_upload('image')) {
            $file_data = $this->upload->data();
            $image_url = $this->input->post('url');

            $this->db->insert('images', [
                'image_name'  => $file_data['file_name'],
                'image_url'   => !empty($image_url) ? $image_url : NULL,
                'upload_date' => date('Y-m-d H:i:s'),
            ]);

            if ($this->input->server('HTTP_HX_REQUEST')) {
                header('HX-Redirect: ' . base_url('upload_banner'));
                exit;
            }
            echo json_encode(['status' => 'success', 'message' => 'Image uploaded successfully!']);
        } else {
            $error = $this->upload->display_errors('', '');

            if ($this->input->server('HTTP_HX_REQUEST')) {
                echo '<div class="alert alert-error text-sm mt-3 rounded-lg"><i class="fas fa-circle-xmark mr-2"></i>' . htmlspecialchars($error) . '</div>';
                return;
            }
            echo json_encode(['status' => 'error', 'message' => $error]);
        }
    }

    public function compress_image() {
        // Load the upload library
        $config['upload_path'] = './uploads/';
        $config['allowed_types'] = 'jpg|jpeg|png|gif';
        $config['max_size'] = 2048;  // Limit size to 2MB
        $config['file_name'] = uniqid() . '_' . $_FILES['image']['name'];  // Rename the image file

        $this->upload->initialize($config);

        if ($this->upload->do_upload('image')) {
            // Upload was successful, get uploaded data
            $file_data = $this->upload->data();

            // Get the form input
            $image_url = $this->input->post('url');

            // Compress the image
            $this->compress_and_save_image($file_data['full_path'], $file_data['file_name']);

            // Insert the image record into the database
            $data = [
                'image_name' => $file_data['file_name'],  // Save the renamed image file name
                'image_url' => !empty($image_url) ? $image_url : NULL,  // Save the URL if provided
                'upload_date' => date('Y-m-d H:i:s'),  // Current date and time
            ];

            $this->db->insert('images', $data);

            // Return success response
            echo json_encode([
                'status' => 'success',
                'message' => 'Image uploaded successfully!'
            ]);
        } else {
            // Upload failed, return error
            echo json_encode([
                'status' => 'error',
                'message' => $this->upload->display_errors()
            ]);
        }
    }

    private function compress_and_save_image($source_path, $file_name) {
        $config['image_library'] = 'gd2';
        $config['source_image'] = $source_path;
        $config['create_thumb'] = FALSE;
        $config['maintain_ratio'] = TRUE;
        $config['quality'] = '75%';
        $config['width'] = 1024;
        $config['height'] = 768;
        $config['new_image'] = './uploads/' . $file_name;

        $this->load->library('image_lib', $config);

        if (!$this->image_lib->resize()) {
            echo json_encode([
                'status' => 'error',
                'message' => $this->image_lib->display_errors()
            ]);
            exit;
        }
    }

    
    public function delete_project_order($imagesid)
    {
        $images = $this->Image_model->get_image_by_id($imagesid);

        if (!empty($images['image_name'])) {
            @unlink('./uploads/' . $images['image_name']);
        }

        $this->Image_model->deleteProject($imagesid);

        if ($this->input->server('HTTP_HX_REQUEST')) {
            $this->output->set_status_header(200);
            exit;
        }
        echo json_encode(['status' => 'success']);
    }
}
