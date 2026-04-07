<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Faq_model extends CI_Model {
    
    public function get_faqs() {
        // Fetch FAQs from the database
        $query = $this->db->get('faqs');
        return $query->result();
    }

    public function get_all_faqs() {
        $query = $this->db->get('faqs');
        return $query->result_array();
    }

    public function get_faq_by_id($id) {
        return $this->db->get_where('faqs', ['id' => $id])->row_array();
    }

    public function add_faq($data) {
        return $this->db->insert('faqs', $data);
    }
    
    public function delete_faq($id) {
        $this->db->where('id', $id);
        return $this->db->delete('faqs');
    }

    public function update_faq($id, $data) {
        $this->db->where('id', $id);
        return $this->db->update('faqs', $data);
    }
    
    
}
