# Task Manager CLI 

A command-line task manager built in Rust.
## Features
- Add tasks with title and priority (Low / Medium / High)
- View all tasks with status indicators
- Mark tasks as complete
- Simple menu-driven interface

## Usage
```bash
cargo run
```
```
1. Add task       → enter title and priority
2. View all tasks → lists all tasks with status
3. Complete task  → mark a task as done
4. Quit           → exit the program
```

## Output Example
```
1. [ ] Learn Rust (High)
2. [ ] Build a CLI app (Medium)
3. [x] Setup Rust environment (Low)
```

## Concepts Used

- Structs with impl blocks
- Enums with pattern matching
- Ownership and borrowing (&, &mut)
- Vec<T> for task storage
- Match guards
- Associated functions and methods

## Project Status

Core CLI complete. Will be upgraded with:
- Option<T> for safe task lookup
- Result<T,E> for error handling
- File persistence to save tasks
- Traits and generics

