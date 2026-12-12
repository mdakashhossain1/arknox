<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class ImageController extends CI_Controller {

    public function __construct() {
        parent::__construct();
        if (!$this->session->userdata('logged_in') || $this->session->userdata('user_role') != 'admin') {
            redirect('login');
        }
        $this->load->model('Image_model');
        $this->load->helper('url');
        $this->load->database();
        $this->load->library('upload');
    }

    public function upload_image() {
        $data['title'] = 'Start Project';
        $data['images'] = $this->Image_model->get_images();
        $this->load->view('admin/upload_banner', $data);
    }

    public function save_image() {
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
            // Check if the error is due to file size
            $error = $this->upload->display_errors('', '');
            if (strpos($error, 'The file you are attempting to upload is larger than the permitted size') !== false) {
                // Ask the user if they want to compress the image
                echo json_encode([
                    'status' => 'ask_compress',
                    'message' => 'The image is larger than 2MB. Do you want to compress it?'
                ]);
            } else {
                // Upload failed, return error
                echo json_encode([
                    'status' => 'error',
                    'message' => $error
                ]);
            }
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
        // Get the project data to find any associated files
        $images = $this->Image_model->get_image_by_id($imagesid);

        // Delete associated files, if they exist
        if (!empty($images['image_name'])) {
            unlink('./uploads/' . $images['image_name']);
        }

        // Delete the project record from the database
        $this->Image_model->deleteProject($imagesid);

        echo json_encode(['status' => 'success']);
    }
}