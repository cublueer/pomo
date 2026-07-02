use std::error::Error;
use std::fs;
use std::path::Path;

#[allow(dead_code)]
pub enum TimerEvent {
    Started { duration_secs: u64 },
    Tick { remaining: u64, total: u64, progress: f64 },
    Completed { task: String },
    Cancelled,
}

pub trait Plugin: Send + Sync {
    #[allow(unused)]
    fn name(&self) -> &'static str;
    fn on_event(&self, event: &TimerEvent);
}

pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
    libraries: Vec<libloading::Library>,
}

impl PluginManager {
    pub fn new() -> Self {
        PluginManager {
            plugins: Vec::new(),
            libraries: Vec::new(),
        }
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn dispatch(&self, event: &TimerEvent) {
        for plugin in &self.plugins {
            plugin.on_event(event);
        }
    }

    pub fn load_dynamic(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        unsafe {
            let lib = libloading::Library::new(path)?;
            let create: libloading::Symbol<
                unsafe extern "C" fn() -> Box<dyn Plugin>,
            > = lib.get(b"_plugin_create")?;
            let plugin = create();
            self.libraries.push(lib);
            self.plugins.push(plugin);
        }
        Ok(())
    }

    pub fn load_from_dir(&mut self, dir: &Path) {
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");

            #[cfg(target_os = "linux")]
            let is_plugin = ext == "so";
            #[cfg(target_os = "macos")]
            let is_plugin = ext == "dylib";
            #[cfg(target_os = "windows")]
            let is_plugin = ext == "dll";
            #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
            let is_plugin = ext == "so" || ext == "dylib" || ext == "dll";

            if is_plugin {
                if let Err(e) = self.load_dynamic(&path) {
                    eprintln!("⚠ 加载插件失败: {} ({})", path.display(), e);
                }
            }
        }
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! register_plugin {
    ($plugin_type:ty) => {
        #[no_mangle]
        pub extern "C" fn _plugin_create() -> Box<dyn $crate::plugin::Plugin> {
            Box::<$plugin_type>::default()
        }
    };
}
