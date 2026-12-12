<?php 
defined('BASEPATH') or exit('No direct script access allowed');

class Footer_code_model extends CI_Model
{
    public function get_footer_code()
    {
        $query = $this->db->get_where('settings', ['key' => 'footer_code']);
        return $query->row()->value ?? '';
    }

    public function update_footer_code($code)
    {
        $this->db->where('key', 'footer_code');
        return $this->db->update('settings', ['value' => $code]);
    }
}
