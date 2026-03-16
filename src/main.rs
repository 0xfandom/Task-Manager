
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

    fn display(&self) {
    let status = match self.status {
        Status::Todo => "[ ]",
        Status::Done => "[x]",
    };

    let priority = match self.priority {
        Priority::Low => "Low",
        Priority::Medium => "Medium",
        Priority::High => "High",
    };

    println!("{} {} ({})", status, self.title, priority);
    }

    fn complete(&mut self) {
    self.status = Status::Done;
    } 
}




fn main() {
    println!("Welcome to Task Manager CLI");
    let mut tasks : Vec<Task> = Vec::new(); // this is how vector owns the task
    let mut task = Task::new("Learn Rust", Priority::High); 
    
    task.display();
    task.complete();
    task.display();
    tasks.push(task);

}
