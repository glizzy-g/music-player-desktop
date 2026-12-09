mod app;

use crate::app::App;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let mut app = App::new()?;

    app.init()
}
