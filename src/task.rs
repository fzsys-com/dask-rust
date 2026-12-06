//! Task scheduling.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub func: String,
    pub args: Vec<String>,
    pub result: Option<String>,
    pub status: TaskStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

pub struct TaskScheduler {
    pub tasks: Vec<Task>,
    workers: usize,
}

impl TaskScheduler {
    pub fn new(workers: usize) -> Self {
        Self {
            tasks: Vec::new(),
            workers,
        }
    }

    pub fn submit(&mut self, func: &str, args: Vec<String>) -> String {
        let id = format!("task-{}", self.tasks.len());
        self.tasks.push(Task {
            id: id.clone(),
            func: func.to_string(),
            args,
            result: None,
            status: TaskStatus::Pending,
        });
        id
    }

    pub fn execute(&mut self) -> Vec<Task> {
        for task in &mut self.tasks {
            task.status = TaskStatus::Running;
            
            // Execute task based on function name
            let func = task.func.clone();
            let args = task.args.clone();
            let result = Self::execute_func_static(&func, &args);
            task.result = Some(result);
            task.status = TaskStatus::Completed;
        }
        
        self.tasks.clone()
    }
    
    fn execute_func_static(func: &str, args: &[String]) -> String {
        match func {
            "add" => {
                let a: f64 = args.first().unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                let b: f64 = args.get(1).unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                format!("{}", a + b)
            }
            "mul" => {
                let a: f64 = args.first().unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                let b: f64 = args.get(1).unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                format!("{}", a * b)
            }
            "sum" => {
                let sum: f64 = args.iter()
                    .map(|a| a.parse().unwrap_or(0.0))
                    .sum();
                format!("{}", sum)
            }
            "map" => {
                args.iter()
                    .map(|a| a.parse::<f64>().unwrap_or(0.0) * 2.0)
                    .map(|x| format!("{}", x))
                    .collect::<Vec<_>>()
                    .join(",")
            }
            _ => "unknown function".to_string(),
        }
    }

    fn execute_func(&self, func: &str, args: &[String]) -> String {
        match func {
            "add" => {
                let a: f64 = args.first().unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                let b: f64 = args.get(1).unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                format!("{}", a + b)
            }
            "mul" => {
                let a: f64 = args.first().unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                let b: f64 = args.get(1).unwrap_or(&"0".to_string()).parse().unwrap_or(0.0);
                format!("{}", a * b)
            }
            "sum" => {
                let sum: f64 = args.iter()
                    .map(|a| a.parse().unwrap_or(0.0))
                    .sum();
                format!("{}", sum)
            }
            "map" => {
                // Map function over data
                args.iter()
                    .map(|a| a.parse::<f64>().unwrap_or(0.0) * 2.0)
                    .map(|x| format!("{}", x))
                    .collect::<Vec<_>>()
                    .join(",")
            }
            _ => "unknown function".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_scheduler_creation() {
        let scheduler = TaskScheduler::new(4);
        assert_eq!(scheduler.workers, 4);
    }

    #[test]
    fn test_submit_and_execute() {
        let mut scheduler = TaskScheduler::new(2);
        scheduler.submit("add", vec!["1".to_string(), "2".to_string()]);
        let results = scheduler.execute();
        assert_eq!(results[0].result, Some("3".to_string()));
    }

    #[test]
    fn test_sum() {
        let mut scheduler = TaskScheduler::new(2);
        scheduler.submit("sum", vec!["1".to_string(), "2".to_string(), "3".to_string()]);
        let results = scheduler.execute();
        assert_eq!(results[0].result, Some("6".to_string()));
    }
}
