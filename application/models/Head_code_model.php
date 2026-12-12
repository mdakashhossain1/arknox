<?php 
defined('BASEPATH') or exit('No direct script access allowed');

class Head_code_model extends CI_Model
{
    public function get_head_code()
    {
        $query = $this->db->get_where('settings', ['key' => 'head_code']);
        return $query->row()->value ?? '';
    }

    public function update_head_code($code)
    {
        $this->db->where('key', 'head_code');
        return $this->db->update('settings', ['value' => $code]);
    }
}
