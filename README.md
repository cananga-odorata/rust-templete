# iam - A Rust Web Service

This project is a web service built with Rust, Actix-web, and SQLx.

## Project Structure

The project follows a layered architecture:

-   `src/config`: Application configuration.
-   `src/db`: Database connection management.
-   `src/domain`: Core business models.
-   `src/repository`: Data access layer.
-   `src/service`: Business logic layer.
-   `src/handler`: API endpoints (Controllers).
-   `src/error`: Custom error types.
-   `src/main.rs`: Application entry point.

## Prerequisites

-   Rust toolchain
-   PostgreSQL database

## Setup

1.  **Clone the repository:**
    ```bash
    git clone <repository-url>
    cd iam
    ```

2.  **Create a `.env` file:**
    Copy the `.env.example` to `.env` and update the `DATABASE_URL` with your database connection string.
    ```bash
    cp .env.example .env
    ```

3.  **Create the database table:**
    Connect to your PostgreSQL database and run the following SQL command:
    ```sql
    CREATE TABLE users (
        id SERIAL PRIMARY KEY,
        username VARCHAR(255) NOT NULL,
        email VARCHAR(255) NOT NULL UNIQUE
    );
    ```

## Running the application

1.  **Build and run the application:**
    ```bash
    cargo run
    ```

2.  **The application will be running at `http://127.0.0.1:8080`**.

## API Endpoints

-   `GET /users`: Get all users.
-   `GET /users/{id}`: Get a user by ID.
-   `POST /users`: Create a new user.

    Example payload for `POST /users`:
    ```json
    {
        "username": "testuser",
        "email": "test@example.com"
    }
    ```
