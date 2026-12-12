<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Image_model extends CI_Model {

public function get_images() {
    $query = $this->db->get('images');
    return $query->result_array();
}

public function deleteProject($imagesid)
{
    $this->db->delete('images', ['id' => $imagesid]);
    return $this->db->affected_rows() > 0;
}
public function get_image_by_id($imagesid) {
    $query = $this->db->get_where('images', ['id' => $imagesid]);
    return $query->row_array();
}

}
