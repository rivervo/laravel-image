//! The service provider.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::config::ImageConfig;
use crate::manager::ImageManager;

/// Registers the [`ImageConfig`] section with the defaults of `config/intervention-image.php`
/// and binds the configured [`ImageManager`] as a singleton (PHP's `intervention.image`,
/// `ImageManager` and `ImageManagerInterface` bindings):
///
/// ```ignore
/// use laravel_image::ImageServiceProvider;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(ImageServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ImageServiceProvider;

impl ServiceProvider for ImageServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<ImageConfig>();
            Ok(ImageManager::new(config.options()))
        });
    }
}
