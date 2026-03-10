<?php
defined('BASEPATH') or exit('No direct script access allowed');

class Portfolio_model extends CI_Model
{
    public function get_all_projects()
    {
        $query = $this->db->get('portfolio_projects');
        $projects = $query->result_array();

        // Get primary image for each project
        foreach ($projects as &$project) {
            $project['images'] = $this->get_project_images($project['id']);
            if (!empty($project['images'])) {
                foreach ($project['images'] as $image) {
                    if ($image['is_primary'] == 1) {
                        $project['image_name'] = $image['image_name'];
                        break;
                    }
                }
                // If no primary image is set, use the first image
                if (empty($project['image_name']) && !empty($project['images'])) {
                    $project['image_name'] = $project['images'][0]['image_name'];
                }
            }
        }

        return $projects;
    }

    public function get_projects_by_category($category)
    {
        $this->db->where('category', $category);
        $query = $this->db->get('portfolio_projects');
        $projects = $query->result_array();

        // Get primary image for each project
        foreach ($projects as &$project) {
            $project['images'] = $this->get_project_images($project['id']);
            if (!empty($project['images'])) {
                foreach ($project['images'] as $image) {
                    if ($image['is_primary'] == 1) {
                        $project['image_name'] = $image['image_name'];
                        break;
                    }
                }
                // If no primary image is set, use the first image
                if (empty($project['image_name']) && !empty($project['images'])) {
                    $project['image_name'] = $project['images'][0]['image_name'];
                }
            }
        }

        return $projects;
    }

    public function get_project_by_id($id)
    {
        $query = $this->db->get_where('portfolio_projects', ['id' => $id]);
        $project = $query->row_array();

        if ($project) {
            $project['images'] = $this->get_project_images($id);
        }

        return $project;
    }

    public function insert_project($data)
    {
        $this->db->insert('portfolio_projects', $data);
        return $this->db->insert_id();
    }

    public function update_project($id, $data)
    {
        $this->db->where('id', $id);
        return $this->db->update('portfolio_projects', $data);
    }

    public function delete_project($id)
    {
        // Delete project images first
        $this->delete_project_images($id);

        // Then delete the project
        $this->db->delete('portfolio_projects', ['id' => $id]);

        // Return true if the deletion was successful
        return $this->db->affected_rows() > 0;
    }

    // Methods for handling project images

    public function get_project_images($project_id)
    {
        $this->db->where('project_id', $project_id);
        $this->db->order_by('is_primary', 'DESC'); // Primary images first
        $query = $this->db->get('portfolio_project_images');
        return $query->result_array();
    }

    public function insert_project_image($data)
    {
        $this->db->insert('portfolio_project_images', $data);
        return $this->db->insert_id();
    }

    public function delete_project_images($project_id)
    {
        $this->db->where('project_id', $project_id);
        $this->db->delete('portfolio_project_images');
        return $this->db->affected_rows() >= 0; // Return true even if no rows were affected
    }

    public function delete_project_image($image_id)
    {
        $this->db->where('id', $image_id);
        $this->db->delete('portfolio_project_images');
        return $this->db->affected_rows() > 0;
    }

    public function set_primary_image($image_id, $project_id)
    {
        // First, set all images for this project as non-primary
        $this->db->where('project_id', $project_id);
        $this->db->update('portfolio_project_images', ['is_primary' => 0]);

        // Then set the selected image as primary
        $this->db->where('id', $image_id);
        $this->db->update('portfolio_project_images', ['is_primary' => 1]);
    }
}
