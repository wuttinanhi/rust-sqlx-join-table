-- Add migration script here
-- 2025_08_24_create_posts_and_comments.sql

-- Drop the comments table first to avoid foreign key constraint issues
DROP TABLE IF EXISTS comments;

-- Drop the posts table
DROP TABLE IF EXISTS posts;
