<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Json_code_model extends CI_Model
{
    public function get_json_code()
    {
        $query = $this->db->get_where('settings', ['key' => 'json_code']);
        return $query->row()->value ?? '';
    }

    public function update_json_code($code)
    {
        $this->db->where('key', 'json_code');
        return $this->db->update('settings', ['value' => $code]);
    }
}
