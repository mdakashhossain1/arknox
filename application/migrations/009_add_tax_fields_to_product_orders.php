<?php
defined('BASEPATH') OR exit('No direct script access allowed');

class Migration_Add_tax_fields_to_product_orders extends CI_Migration {

    public function up()
    {
        // Add tax-related fields to product_orders table
        $fields = array(
            'subtotal' => array(
                'type' => 'DECIMAL',
                'constraint' => '10,2',
                'default' => 0.00,
                'after' => 'price'
            ),
            'tax_rate' => array(
                'type' => 'DECIMAL',
                'constraint' => '5,2',
                'default' => 0.00,
                'after' => 'subtotal'
            ),
            'tax_amount' => array(
                'type' => 'DECIMAL',
                'constraint' => '10,2',
                'default' => 0.00,
                'after' => 'tax_rate'
            )
        );

        $this->dbforge->add_column('product_orders', $fields);
    }

    public function down()
    {
        // Remove tax-related fields from product_orders table
        $this->dbforge->drop_column('product_orders', 'subtotal');
        $this->dbforge->drop_column('product_orders', 'tax_rate');
        $this->dbforge->drop_column('product_orders', 'tax_amount');
    }
}
