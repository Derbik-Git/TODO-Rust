mod models;
mod repositories;
mod services;
mod handlers;

use rusqlite::Connection;

use handlers::task_handler::TaskHandler;
use repositories::task_repository::TaskRepository;
use services::task_service::TaskService;

use std::io::{self, Write};

fn main() {
    let conn = Connection::open("tasks.db").expect("Failed to open DB");

    // зависимости вручную "прокидываются" — как в DI
    let repo = TaskRepository::new(&conn);
    let service = TaskService::new(repo);
    let handler = TaskHandler::new(service);

    handler.service.init().expect("DB init error");

    loop {
        println!("\n=== TASK TRACKER ===");
        println!("1) Добавить");
        println!("2) Список");
        println!("3) Посмотреть");
        println!("4) Редактировать");
        println!("5) Удалить");
        println!("6) Статус");
        println!("0) Выход");

        print!("Выбор: ");
        io::stdout().flush().unwrap();

        let mut s = String::new();
        io::stdin().read_line(&mut s).unwrap();
        match s.trim() {
            "1" => handler.add(),
            "2" => handler.list(),
            "3" => handler.view(),
            "4" => handler.edit(),
            "5" => handler.delete(),
            "6" => handler.change_status(),
            "0" => break,
            _ => println!("Неверная команда"),
        }
    }
}