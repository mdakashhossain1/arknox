# Profile Lock Feature Setup

## Overview
Added a new database field `profile_locked` to control user profile editing permissions from the database.

## Database Migration

### Step 1: Run the SQL Migration
Execute the SQL file to add the new column to your database:

1. **Option A: Using phpMyAdmin**
   - Open phpMyAdmin (http://localhost/phpmyadmin)
   - Select your database
   - Click on "SQL" tab
   - Open the file: `add_profile_locked_column.sql`
   - Copy and paste the SQL content
   - Click "Go" to execute

2. **Option B: Using MySQL Command Line**
   ```bash
   mysql -u your_username -p your_database_name < add_profile_locked_column.sql
   ```

### Step 2: Verify the Changes
After running the migration, verify that:
- The `profile_locked` column was added to the `users` table
- Existing users with KYC documents have `profile_locked` = 1
- New users have `profile_locked` = 0 (default)

## How It Works

### Database Field
```sql
Column: profile_locked
Type: TINYINT(1)
Default: 0
Values: 0 = unlocked (can edit), 1 = locked (cannot edit)
```

### Automatic Locking
When a user uploads their KYC document, the system automatically:
- Sets `profile_locked = 1` in the database
- Prevents any further edits to personal information
- Allows only profile picture updates

### Manual Admin Control
Administrators can manually lock/unlock any user profile by updating the database:

**Lock a profile:**
```sql
UPDATE users SET profile_locked = 1 WHERE email = 'user@example.com';
```

**Unlock a profile:**
```sql
UPDATE users SET profile_locked = 0 WHERE email = 'user@example.com';
```

## Code Changes Made

### 1. View (general_setting.php)
- Line 110: Checks `profile_locked` field from database instead of just KYC status
- Lines 114-130: Shows appropriate lock message (KYC or admin lock)

### 2. Controller (Users.php)
- Line 382: Checks `profile_locked` field from database
- Line 460: Automatically sets `profile_locked = 1` when KYC is uploaded
- Line 401: Updated error message to be generic

### 3. SQL Migration (add_profile_locked_column.sql)
- Adds the new `profile_locked` column
- Updates existing users with KYC documents to be locked

## User Experience

### When Profile is Locked by KYC:
```
⚠️ Profile Locked
Your profile information has been locked because you have uploaded your KYC document.
ℹ️ You can still update your profile picture, but other personal information cannot be modified.
```

### When Profile is Locked by Admin:
```
⚠️ Profile Locked
Your profile information has been locked by the administrator for security purposes.
ℹ️ You can still update your profile picture, but other personal information cannot be modified.
```

## Security Features

✅ **Database-Level Control** - Not relying on JavaScript or frontend checks
✅ **Server-Side Validation** - All validation happens in PHP controller
✅ **Automatic Locking** - Profile locks automatically when KYC is uploaded
✅ **Admin Override** - Admins can manually lock/unlock profiles in database
✅ **Audit Trail** - Lock reason is clear (KYC upload or admin action)

## Testing

1. **Test KYC Upload Lock:**
   - Create a new user
   - Upload KYC document
   - Verify profile is locked automatically
   - Try to edit personal info (should fail)
   - Verify profile picture can still be updated

2. **Test Admin Manual Lock:**
   - Select a user without KYC
   - Run: `UPDATE users SET profile_locked = 1 WHERE id = [user_id]`
   - Login as that user
   - Verify profile is locked
   - Verify message shows "administrator" reason

3. **Test Unlock:**
   - Run: `UPDATE users SET profile_locked = 0 WHERE id = [user_id]`
   - Login as that user
   - Verify profile can be edited again

## Migration Rollback

If you need to remove this feature:

```sql
-- Remove the profile_locked column
ALTER TABLE users DROP COLUMN profile_locked;
```

Then revert the code changes in:
- `application/views/users/general_setting.php` (Line 110-112)
- `application/controllers/Users.php` (Lines 382, 460)
