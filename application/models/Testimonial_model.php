<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Testimonial_model extends CI_Model
{

    public function get_testimonials()
    {
        $query = $this->db->get('video_testimonials');
        return $query->result();
    }

    public function get_testimonialss()
    { // admin get testimonials
        return $this->db->get('video_testimonials')->result_array();
    }

    public function get_testimonial_by_id($id) {
        return $this->db->get_where('video_testimonials', ['id' => $id])->row_array();
    }

    public function add_testimonial($data) {
        return $this->db->insert('video_testimonials', $data);
    }

    public function update_testimonial($data) {
        $this->db->where('id', $data['id']);
        return $this->db->update('video_testimonials', $data);
    }

    public function delete_testimonial($id) {
        $this->db->where('id', $id);
        return $this->db->delete('video_testimonials');
    }

}
