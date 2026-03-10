<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Face Validation Service
 * Simple face validation for profile picture uploads
 */
class Face_validation_service
{
    private $CI;

    // Basic validation rules
    private $config = [
        'min_image_width' => 200,
        'min_image_height' => 200,
        'max_image_width' => 2000,
        'max_image_height' => 2000,
        'allowed_formats' => ['jpg', 'jpeg', 'png'],
        'max_file_size' => 5242880, // 5MB in bytes
    ];

    public function __construct()
    {
        $this->CI =& get_instance();
        $this->CI->load->helper(['file', 'url']);
    }
    
    /**
     * Validate image file for basic requirements
     *
     * @param array $file_info File information from $_FILES
     * @return array Validation result
     */
    public function validate_image_file($file_info)
    {
        $result = [
            'valid' => true,
            'errors' => []
        ];

        // Check if file exists and was uploaded
        if (!isset($file_info['tmp_name']) || !is_uploaded_file($file_info['tmp_name'])) {
            $result['valid'] = false;
            $result['errors'][] = 'No valid file uploaded';
            return $result;
        }

        // Check file size
        if ($file_info['size'] > $this->config['max_file_size']) {
            $result['valid'] = false;
            $result['errors'][] = 'File size exceeds maximum limit of 5MB';
        }

        // Check file format
        $file_extension = strtolower(pathinfo($file_info['name'], PATHINFO_EXTENSION));
        if (!in_array($file_extension, $this->config['allowed_formats'])) {
            $result['valid'] = false;
            $result['errors'][] = 'Invalid file format. Only JPG, JPEG, and PNG are allowed';
        }

        // Check if it's actually an image
        $image_info = getimagesize($file_info['tmp_name']);
        if ($image_info === false) {
            $result['valid'] = false;
            $result['errors'][] = 'File is not a valid image';
            return $result;
        }

        // Check image dimensions
        $width = $image_info[0];
        $height = $image_info[1];

        if ($width < $this->config['min_image_width'] || $height < $this->config['min_image_height']) {
            $result['valid'] = false;
            $result['errors'][] = "Image dimensions too small. Minimum size is {$this->config['min_image_width']}x{$this->config['min_image_height']} pixels";
        }

        return $result;
    }
}
