use std::io::{self, Write};
use crate::services::task_service::TaskService;

pub struct TaskHandler<'a> {
    service: TaskService<'a>,
}

impl<'a> TaskHandler<'a> {
    pub fn new(service: TaskService<'a>) -> Self {
        Self { service }
    }

    fn read_line() -> String {
        let mut s = String::new();
        io::stdin().read_line(&mut s).ok();
        s.trim().to_string()
    }

    pub fn add(&self) {
        print!("Заголовок: ");
        io::stdout().flush().unwrap();
        let title = Self::read_line();
        if title.is_empty() {
            println!("Заголовок пустой");
            return;
        }

        print!("Описание: ");
        io::stdout().flush().unwrap();
        let desc = Self::read_line();
        let desc = if desc.is_empty() { None } else { Some(desc) };

        if let Err(e) = self.service.add_task(title, desc) {
            println!("Ошибка: {}", e);
        } else {
            println!("Задача добавлена.");
        }
    }

    pub fn list(&self) {
        match self.service.list_tasks() {
            Ok(tasks) => {
                println!("{:<4} {:<20} {:<12} {}", "ID", "Title", "Status", "Created");
                for t in tasks {
                    println!("{:<4} {:<20} {:<12} {}", t.id, t.title, t.status, t.created_at);
                }
            }
            Err(e) => println!("Ошибка: {}", e),
        }
    }

    pub fn view(&self) {
        print!("ID: ");
        io::stdout().flush().unwrap();
        if let Ok(id) = Self::read_line().parse::<i64>() {
            match self.service.get_task(id) {
                Ok(Some(t)) => {
                    println!("--- Задача #{} ---", t.id);
                    println!("Title: {}", t.title);
                    println!("Desc : {}", t.description.unwrap_or("(empty)".to_string()));
                    println!("Status: {}", t.status);
                    println!("Created at: {}", t.created_at);
                }
                Ok(None) => println!("Не найдено"),
                Err(e) => println!("Ошибка: {}", e),
            }
        }
    }

    pub fn edit(&self) {
        print!("ID: "); io::stdout().flush().unwrap();
        let id = match Self::read_line().parse::<i64>() {
            Ok(v) => v,
            Err(_) => return println!("Неверный ID"),
        };

        print!("Новый заголовок (пусто = не менять): ");
        io::stdout().flush().unwrap();
        let title = Self::read_line();
        let title = if title.is_empty() { None } else { Some(title) };

        print!("Новое описание (пусто = не менять): ");
        io::stdout().flush().unwrap();
        let desc = Self::read_line();
        let desc = if desc.is_empty() { None } else { Some(desc) };

        match self.service.update_task(id, title, desc) {
            Ok(true) => println!("Обновлено."),
            Ok(false) => println!("Задача не найдена."),
            Err(e) => println!("Ошибка: {}", e),
        }
    }

    pub fn delete(&self) {
        print!("ID: "); io::stdout().flush().unwrap();
        let id = match Self::read_line().parse::<i64>() {
            Ok(v) => v, Err(_) => return println!("Неверный ID"),
        };

        match self.service.delete_task(id) {
            Ok(true) => println!("Удалено."),
            Ok(false) => println!("Не найдено."),
            Err(e) => println!("Ошибка: {}", e),
        }
    }

    pub fn change_status(&self) {
        print!("ID: "); io::stdout().flush().unwrap();
        let id = match Self::read_line().parse::<i64>() {
            Ok(v) => v, Err(_) => return println!("Неверный ID"),
        };

        println!("Выберите статус: 1) Todo  2) InProgress  3) Done");
        print!("Ваш выбор: "); io::stdout().flush().unwrap();
        let v = Self::read_line();

        let status = match v.as_str() {
            "1" => "Todo",
            "2" => "InProgress",
            "3" => "Done",
            other => other,
        };

        match self.service.change_status(id, status.to_string()) {
            Ok(true) => println!("Статус изменён."),
            Ok(false) => println!("Задача не найдена."),
            Err(e) => println!("Ошибка: {}", e),
        }
    }
}