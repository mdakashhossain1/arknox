ALTER TABLE `project_orders`
  ADD COLUMN `gst_applicable` tinyint(1) NOT NULL DEFAULT 1 AFTER `payment_structure`;

UPDATE `project_orders` SET `gst_applicable` = 0 WHERE `id` = 91;
