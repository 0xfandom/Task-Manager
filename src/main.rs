use std::io;


#[derive(Debug)]
enum Priority {
    Low , 
    Medium ,
    High,
}

#[derive(Debug)]
enum Status {
    Todo,
    Done
} 

#[derive(Debug)]
struct Task {
    title: String,
    priority: Priority,
    status: Status,
}

impl Task {
    fn new(title: &str, priority: Priority) -> Task {
        Task {
            title: title.to_string(),
            priority,
            status: Status::Todo,  // always starts as Todo
        }
    }

    fn display(&self , index: usize) {
    let status = match self.status {
        Status::Todo => "[ ]",
        Status::Done => "[x]",
    };

    let priority = match self.priority {
        Priority::Low => "Low",
        Priority::Medium => "Medium",
        Priority::High => "High",
    };

    println!("{} , {} {} ({})",index, status, self.title, priority);
    }

    fn complete(&mut self) {
    self.status = Status::Done;
    } 
}

fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn add_task(tasks: &mut Vec<Task>) {
    println!("Enter task title:");
    let title = read_input();

    println!("Enter priority (1=Low, 2=Medium, 3=High):");
    let priority = match read_input().as_str() {
        "1" => Priority::Low,
        "2" => Priority::Medium,
        "3" => Priority::High,
        _   => {
            println!("Invalid priority, setting to Low");
            Priority::Low
        }
    };

    tasks.push(Task::new(&title, priority));
    println!("✅ Task added!");
}

fn view_tasks(tasks: &Vec<Task>) {
    if tasks.is_empty() {
        println!("No tasks yet.");
        return;
    }

    println!("\nYour tasks:");
    for (i, task) in tasks.iter().enumerate() {
        task.display(i + 1);
    }
}

fn complete_task(tasks: &mut Vec<Task>) {
    if tasks.is_empty() {
        println!("No tasks yet.");
        return;
    }

    view_tasks(tasks);
    println!("Enter task number to complete:");

    let input = read_input();
    let index: usize = match input.parse::<usize>() {
        Ok(n) if n > 0 && n <= tasks.len() => n - 1,
        _ => {
            println!("Invalid number.");
            return;
        }
    };

    match tasks.get_mut(index) {
    Some(task) => {
        task.complete();
        println!("Task completed!");
    }
    None => println!("Task not found."),
}
}


fn main() {
    println!("Welcome to Task Manager CLI");
    let mut tasks : Vec<Task> = Vec::new(); // this is how vector owns the task
   loop {
        println!("\nWhat do you want to do?");
        println!("1. Add task");
        println!("2. View all tasks");
        println!("3. Complete a task");
        println!("4. Quit");

        let choice = read_input();

        match choice.as_str() {
            "1" => add_task(&mut tasks),
            "2" => view_tasks(&tasks),
            "3" => complete_task(&mut tasks),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, try again."),
        }
    }

}
