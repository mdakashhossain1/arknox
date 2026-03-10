-- Migration: Add profile_locked column to users table
-- This field will control whether a user's profile can be edited

ALTER TABLE `users`
ADD COLUMN `profile_locked` TINYINT(1) NOT NULL DEFAULT 0 COMMENT 'Profile lock status: 0=unlocked, 1=locked'
AFTER `kyc_document`;

-- Update existing users: Lock profiles if KYC document is uploaded
UPDATE `users`
SET `profile_locked` = 1
WHERE `kyc_document` IS NOT NULL AND `kyc_document` != '';

-- Show the updated table structure
DESC `users`;
