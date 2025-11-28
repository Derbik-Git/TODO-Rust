use crate::repositories::task_repository::TaskRepository;
use crate::models::task::Task;
use rusqlite::Result;

pub struct TaskService<'a> {
    repo: TaskRepository<'a>,
}

impl<'a> TaskService<'a> {
    pub fn new(repo: TaskRepository<'a>) -> Self {
        Self { repo }
    }

    pub fn init(&self) -> Result<()> {
        self.repo.init()
    }

    pub fn add_task(&self, title: String, description: Option<String>) -> Result<()> {
        let task = Task::new(title, description);
        self.repo.create(&task)
    }

    pub fn list_tasks(&self) -> Result<Vec<Task>> {
        self.repo.get_all()
    }

    pub fn get_task(&self, id: i64) -> Result<Option<Task>> {
        self.repo.get(id)
    }

    pub fn update_task(
        &self,
        id: i64,
        title: Option<String>,
        description: Option<String>
    ) -> Result<bool> {

        if let Some(mut task) = self.repo.get(id)? {
            if let Some(t) = title { task.title = t; }
            if let Some(d) = description { task.description = Some(d); }

            self.repo.update(&task)?;
            return Ok(true);
        }

        Ok(false)
    }

    pub fn change_status(&self, id: i64, status: String) -> Result<bool> {
        if let Some(mut task) = self.repo.get(id)? {
            task.status = status;
            self.repo.update(&task)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn delete_task(&self, id: i64) -> Result<bool> {
        if self.repo.get(id)?.is_some() {
            self.repo.delete(id)?;
            return Ok(true);
        }
        Ok(false)
    }
}