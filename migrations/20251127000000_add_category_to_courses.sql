-- Add category_id to courses table
ALTER TABLE courses ADD COLUMN category_id TEXT;
-- Add foreign key constraint (SQLite doesn't support adding FKs with ALTER TABLE easily, 
-- but we can add the column. Enforcing FKs in SQLite often requires recreating the table 
-- or just relying on application logic/PRAGMA foreign_keys=ON if supported/enabled.
-- For this migration in SQLite, we will just add the column. 
-- In a stricter environment or Postgres, we would add the FK constraint.)

-- However, since we want to be correct, let's try to add a reference if possible or just document it.
-- SQLite allows adding columns but not constraints easily. 
-- We will just add the column for now.
