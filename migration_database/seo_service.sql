-- SEO monthly service. Run once in phpMyAdmin, after gst_applicable.sql.
ALTER TABLE `project_orders`
  ADD COLUMN `service_type` varchar(20) NOT NULL DEFAULT 'project' AFTER `gst_applicable`,
  ADD COLUMN `monthly_amount` decimal(10,2) DEFAULT NULL AFTER `service_type`,
  ADD COLUMN `billing_day` tinyint(2) DEFAULT NULL AFTER `monthly_amount`;

ALTER TABLE `payment_periods`
  ADD COLUMN `billing_month` char(7) DEFAULT NULL AFTER `label`,
  ADD UNIQUE KEY `uniq_project_billing_month` (`project_order_id`, `billing_month`);
