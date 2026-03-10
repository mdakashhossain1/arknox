-- Add GST breakdown fields to razorpay_orders table
-- This allows storing GST information for Razorpay payments

-- Add payment_id column to link with payment_periods table
ALTER TABLE `razorpay_orders`
ADD COLUMN `payment_id` INT(11) NULL AFTER `user_id`,
ADD INDEX `idx_payment_id` (`payment_id`);

-- Add gst_breakdown column to store GST details as JSON
ALTER TABLE `razorpay_orders`
ADD COLUMN `gst_breakdown` TEXT NULL AFTER `amount`,
COMMENT = 'JSON field storing base_amount, tax_amount, tax_rate, and total_amount';

-- Optional: Add comment to existing amount column for clarity
ALTER TABLE `razorpay_orders`
MODIFY COLUMN `amount` DECIMAL(10,2) NOT NULL COMMENT 'Total amount including GST';

-- Check the updated table structure
DESCRIBE `razorpay_orders`;

-- Sample query to verify GST breakdown storage (for testing)
-- SELECT
--     id,
--     order_id,
--     payment_id,
--     amount,
--     gst_breakdown,
--     status,
--     created_at
-- FROM razorpay_orders
-- ORDER BY id DESC
-- LIMIT 5;
