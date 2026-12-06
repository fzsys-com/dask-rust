//! dask-rust: Parallel computing and task scheduling.

mod cli;
mod task;

use clap::Parser;
use cli::{Args, Command};
use task::TaskScheduler;

fn main() {
    let args = Args::parse();
    
    let mut scheduler = TaskScheduler::new(args.workers);
    
    match &args.command {
        Some(Command::Submit(submit_args)) => {
            let args_vec: Vec<String> = submit_args
                .args
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            let id = scheduler.submit(&submit_args.task, args_vec);
            let results = scheduler.execute();
            for r in results {
                println!("{}: {}({}) = {}", r.id, r.func, r.args.join(","), r.result.unwrap_or_default());
            }
        }
        Some(Command::Map(map_args)) => {
            let args_vec: Vec<String> = map_args
                .data
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            let id = scheduler.submit(&map_args.func, args_vec);
            let results = scheduler.execute();
            for r in results {
                println!("{}: {}({}) = {}", r.id, r.func, r.args.join(","), r.result.unwrap_or_default());
            }
        }
        Some(Command::Reduce(reduce_args)) => {
            let args_vec: Vec<String> = reduce_args
                .data
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            let id = scheduler.submit(&reduce_args.func, args_vec);
            let results = scheduler.execute();
            for r in results {
                println!("{}: {}({}) = {}", r.id, r.func, r.args.join(","), r.result.unwrap_or_default());
            }
        }
        Some(Command::Info) => {
            println!("Workers: {}", args.workers);
            println!("Tasks: {}", scheduler.tasks.len());
        }
        Some(Command::Help) | None => {
            use clap::CommandFactory;
            Args::command().print_help().unwrap();
        }
    }
}
