use crate::error::Error;
use ruff_db::files::{File, Files};
use ruff_db::source::source_text;
use ruff_db::system::{InMemorySystem, System, SystemVirtualPath};
use ruff_db::vendored::VendoredFileSystem;

#[salsa::db]
#[derive(Default)]
pub struct PythonDatabase {
    storage: salsa::Storage<Self>,
    files: Files,
    system: InMemorySystem,
}

impl PythonDatabase {
    pub fn load(&mut self, text: &str) -> Result<File, Error> {
        let path = SystemVirtualPath::new("main.py");
        self.system.fs().write_virtual_file(path, text);
        let file = match self.files.try_virtual_file(path) {
            Some(file) => {
                file.sync(self);
                file.file()
            }
            None => self.files.virtual_file(self, path).file(),
        };
        if let Some(error) = source_text(self, file).read_error() {
            return Err(error.clone().into());
        }
        Ok(file)
    }
}

#[salsa::db]
impl salsa::Database for PythonDatabase {}

#[salsa::db]
impl ruff_db::Db for PythonDatabase {
    fn vendored(&self) -> &VendoredFileSystem {
        ty_vendored::file_system()
    }

    fn system(&self) -> &dyn System {
        &self.system
    }

    fn files(&self) -> &Files {
        &self.files
    }
}

#[salsa::db]
impl ty_module_resolver::Db for PythonDatabase {}

#[salsa::db]
impl ty_python_core::Db for PythonDatabase {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }
}
