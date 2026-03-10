-- =====================================================
-- Cashfree Payment Gateway Integration SQL
-- =====================================================
-- This file contains all database changes needed for
-- Cashfree payment gateway integration
-- =====================================================

-- Create Cashfree Orders Table
CREATE TABLE IF NOT EXISTS `cashfree_orders` (
  `id` int(11) NOT NULL AUTO_INCREMENT,
  `order_id` varchar(255) NOT NULL COMMENT 'Internal order ID',
  `payment_id` int(11) NOT NULL COMMENT 'References payment_periods.id',
  `user_id` int(11) NOT NULL COMMENT 'References users.id',
  `base_amount` decimal(10,2) NOT NULL COMMENT 'Base amount before tax',
  `tax_amount` decimal(10,2) NOT NULL COMMENT 'GST amount (18%)',
  `total_amount` decimal(10,2) NOT NULL COMMENT 'Total amount including tax',
  `cashfree_order_id` varchar(255) DEFAULT NULL COMMENT 'Cashfree cf_order_id',
  `payment_session_id` varchar(255) DEFAULT NULL COMMENT 'Cashfree payment session ID',
  `status` varchar(50) DEFAULT 'created' COMMENT 'Order status: created, completed, failed',
  `created_at` datetime DEFAULT NULL,
  `updated_at` datetime DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `order_id` (`order_id`),
  KEY `payment_id` (`payment_id`),
  KEY `user_id` (`user_id`),
  KEY `status` (`status`),
  KEY `created_at` (`created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Insert Cashfree Settings (if not exists)
INSERT INTO `settings` (`key`, `value`)
SELECT 'cashfree_settings', JSON_OBJECT(
    'live_app_id', '',
    'live_secret_key', '',
    'test_app_id', 'TEST107337265b1f2a26fdef5a07830a62733701',
    'test_secret_key', 'cfsk_ma_test_30c7fac512af3c1b09b9a0932c675166_0e7f9382',
    'webhook_secret', 'hjsc6xm0gj79zsy4z00n',
    'is_active', false
)
WHERE NOT EXISTS (
    SELECT 1 FROM `settings` WHERE `key` = 'cashfree_settings'
);

-- Add indexes for better query performance
ALTER TABLE `cashfree_orders`
ADD INDEX `idx_cashfree_order_id` (`cashfree_order_id`),
ADD INDEX `idx_payment_session_id` (`payment_session_id`);

-- =====================================================
-- Sample Query to Check Configuration
-- =====================================================
-- Run this to verify Cashfree settings are saved:
-- SELECT * FROM settings WHERE `key` = 'cashfree_settings';

-- Run this to check cashfree orders:
-- SELECT * FROM cashfree_orders ORDER BY id DESC LIMIT 10;

-- =====================================================
-- Cleanup Query (Use with caution - for testing only)
-- =====================================================
-- To reset Cashfree data during testing:
-- DELETE FROM cashfree_orders;
-- DELETE FROM settings WHERE `key` = 'cashfree_settings';
-- DROP TABLE IF EXISTS cashfree_orders;

-- =====================================================
-- End of SQL File
-- =====================================================
