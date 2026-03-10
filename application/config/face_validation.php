<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/*
|--------------------------------------------------------------------------
| Face Validation Configuration
|--------------------------------------------------------------------------
|
| Basic settings for face validation in profile picture uploads
|
*/

// Enable/disable face validation globally
$config['face_validation_enabled'] = TRUE;

// Image file validation settings
$config['face_validation_image'] = [
    'min_width' => 200,
    'min_height' => 200,
    'max_width' => 2000,
    'max_height' => 2000,
    'max_file_size' => 5242880, // 5MB in bytes
    'allowed_formats' => ['jpg', 'jpeg', 'png']
];


