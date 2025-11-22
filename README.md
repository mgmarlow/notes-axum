# Notes

A simple note-taking application built with Axum, Diesel, and SQLite.

## Setup

### 1. Environment Configuration

Create a `.env` file in the project root:

```bash
DATABASE_URL=db/database.db
```

This tells Diesel where to find your SQLite database file.

### 2. Install Dependencies

Install required dependencies (e.g. Diesel CLI):

```bash
make install
```

### 3. Initialize the Database

Run the setup command to create the database, run migrations, and seed test data:

```bash
make setup
```

Or manually:

```bash
mkdir -p db
diesel migration run
sqlite3 db/database.db < seed.sql
```

### 4. Run the Application

```bash
make run
```

The server will start on `http://localhost:3000`.

## Available Routes

- `GET /` - Welcome page
- `GET /notes` - List all notes

## Makefile Commands

- `make install` - Install system dependencies
- `make setup` - Complete first-time setup (database + migrations + seed data)
- `make run` - Run the application in development mode
- `make build` - Build the release binary
- `make migrate` - Run database migrations
- `make seed` - Seed the database with test data
- `make clean` - Clean build artifacts and reset the database
