use app_i18n::Locale;
use app_theme::ThemeMode;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Application {
    id: Uuid,
    name: String,
    locale: Locale,
    theme: ThemeMode,
}

impl Application {
    pub fn new(name: impl Into<String>, locale: Locale, theme: ThemeMode) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            locale,
            theme,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn locale(&self) -> &Locale {
        &self.locale
    }
    pub fn theme(&self) -> ThemeMode {
        self.theme
    }
}
