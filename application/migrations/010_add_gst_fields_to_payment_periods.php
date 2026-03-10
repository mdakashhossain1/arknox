<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Migration_Add_gst_fields_to_payment_periods extends CI_Migration {

    public function up()
    {
        // Add GST-related fields to payment_periods table
        $fields = array(
            'base_amount' => array(
                'type' => 'DECIMAL',
                'constraint' => '10,2',
                'default' => 0.00,
                'after' => 'amount'
            ),
            'gst_rate' => array(
                'type' => 'DECIMAL',
                'constraint' => '5,2',
                'default' => 18.00,
                'after' => 'base_amount'
            ),
            'gst_amount' => array(
                'type' => 'DECIMAL',
                'constraint' => '10,2',
                'default' => 0.00,
                'after' => 'gst_rate'
            )
        );

        $this->dbforge->add_column('payment_periods', $fields);

        // Update existing records to calculate GST
        $this->db->query("
            UPDATE payment_periods 
            SET 
                base_amount = ROUND(amount / 1.18, 2),
                gst_rate = 18.00,
                gst_amount = ROUND(amount - (amount / 1.18), 2)
            WHERE base_amount = 0.00 OR base_amount IS NULL
        ");
    }

    public function down()
    {
        // Remove GST fields
        $this->dbforge->drop_column('payment_periods', 'base_amount');
        $this->dbforge->drop_column('payment_periods', 'gst_rate');
        $this->dbforge->drop_column('payment_periods', 'gst_amount');
    }
}
