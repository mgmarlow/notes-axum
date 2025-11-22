-- Seed data for notes table
INSERT INTO notes (title, body, created_at) VALUES
  ('Welcome to Notes', 'This is your first note. You can add, edit, and delete notes as needed.', CURRENT_TIMESTAMP),
  ('Meeting Notes', 'Discussed project roadmap for Q1. Key deliverables include authentication system and API endpoints.', CURRENT_TIMESTAMP),
  ('Shopping List', 'Milk, eggs, bread, coffee, apples, chicken, rice', CURRENT_TIMESTAMP),
  ('Book Ideas', 'Fiction: A story about time travel in small-town America. Non-fiction: History of open source software.', CURRENT_TIMESTAMP),
  ('Recipe: Pasta Carbonara', 'Ingredients: spaghetti, eggs, parmesan, pancetta, black pepper. Cook pasta, fry pancetta, mix with egg and cheese mixture.', CURRENT_TIMESTAMP);
