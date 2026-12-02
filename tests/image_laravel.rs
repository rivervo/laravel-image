//! intervention/image-laravel's tests (`FacadeTest`, `ImageResponseFactoryTest`), ported.

use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::http::{Response, UploadedFile};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_image::{
    EncoderOptions, FileExtension, Format, Image, ImageConfig, ImageError, ImageManager, ImageResponseFactory,
    ImageServiceProvider, MediaType,
};

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
struct Upload {
    #[validate(required)]
    image: UploadedFile,
}

async fn upload(laravel::validation::Valid(form): laravel::validation::Valid<Upload>) -> laravel::Result<String> {
    let mut image = Image::decode(&form.image)?;
    image.resize(30, 20)?;
    Ok(format!(
        "{}x{} {}",
        image.width(),
        image.height(),
        image.origin().media_type()
    ))
}

async fn show() -> laravel::Result<Response> {
    let mut image = Image::create_image(3, 2)?;
    image.fill("f50", None, None)?;
    Ok(image.response(Format::Gif, EncoderOptions::new())?)
}

async fn show_webp() -> laravel::Result<Response> {
    let image = Image::decode(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test.jpg"))?;
    Ok(image.response("image/webp", EncoderOptions::new().quality(65))?)
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ImageServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/image", show);
                route.get("/image/webp", show_webp);
                route.post("/upload", upload);
            });
        })
}

fn create() -> Application {
    configure().create()
}

fn create_configured() -> Application {
    configure()
        .with_config(|config, _| {
            let image = config.section_mut::<ImageConfig>();
            image.decode_animation = false;
            image.background_color = "000000".to_owned();
            image.strip = true;
        })
        .create()
}

fn red_image() -> Image {
    let mut image = ImageManager::using_driver().create_image(3, 2).unwrap();
    image.fill("f50", None, None).unwrap();
    image
}

fn gif_image() -> Image {
    let gif = red_image()
        .encode_using_format(Format::Gif, EncoderOptions::new())
        .unwrap();
    ImageManager::using_driver().decode(gif).unwrap()
}

#[track_caller]
fn assert_response(response: &Response, media_type: &str) {
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers().get("content-type").unwrap(), media_type);
}

// FacadeTest

#[laravel::test(app = create)]
fn the_default_configuration_matches_php(_app: Application) {
    let manager = ImageManager::configured();
    assert!(manager.config().auto_orientation);
    assert!(manager.config().decode_animation);
    assert_eq!(manager.config().background_color, "ffffff");
    assert!(!manager.config().strip);
    assert_eq!(laravel::config().get::<ImageConfig>().unwrap().driver, "gd");
}

#[laravel::test(app = create_configured)]
async fn image_manager_uses_configured_options(_app: Application) -> laravel::Result<()> {
    let manager = laravel::resolve::<ImageManager>().await?;
    assert!(!manager.config().decode_animation);
    assert_eq!(manager.config().background_color, "000000");
    assert!(manager.config().strip);

    // The facade uses the same configuration.
    let image = Image::create_image(2, 2)?;
    assert_eq!(image.config(), manager.config());
    Ok(())
}

#[laravel::test(app = create)]
async fn read_an_uploaded_image(app: Application) {
    app.post("/upload")
        .attach("image", Attachment::fake_image("image.png", 64, 48))
        .await
        .assert_ok()
        .assert_see("30x20 image/png");
}

#[laravel::test(app = create)]
fn throws_when_reading_a_non_existent_image(_app: Application) {
    let error = Image::decode("path/to/non_existent_image.jpg").unwrap_err();
    assert!(matches!(error, ImageError::DirectoryNotFound(_)), "{error:?}");
}

#[laravel::test(app = create)]
fn create_an_image(_app: Application) -> laravel::Result<()> {
    let image = Image::create_image(20, 10)?;
    assert_eq!((image.width(), image.height()), (20, 10));
    Ok(())
}

#[laravel::test(app = create)]
fn throws_when_creating_an_image_with_invalid_dimensions(_app: Application) {
    assert!(matches!(
        Image::create_image(0, 10),
        Err(ImageError::InvalidArgument(_))
    ));
}

// ImageResponseFactoryTest

#[laravel::test]
fn default_format() -> laravel::Result<()> {
    assert_response(
        &ImageResponseFactory::make(&red_image(), None, EncoderOptions::new())?,
        "image/jpeg",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), None, EncoderOptions::new())?,
        "image/gif",
    );
    Ok(())
}

#[laravel::test]
fn non_default_format() -> laravel::Result<()> {
    assert_response(
        &ImageResponseFactory::make(&red_image(), Format::Gif, EncoderOptions::new())?,
        "image/gif",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), Format::Jpeg, EncoderOptions::new())?,
        "image/jpeg",
    );
    Ok(())
}

#[laravel::test]
fn string_format() -> laravel::Result<()> {
    assert_response(
        &ImageResponseFactory::make(&red_image(), "gif", EncoderOptions::new())?,
        "image/gif",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), "jpg", EncoderOptions::new())?,
        "image/jpeg",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), "image/jpeg", EncoderOptions::new())?,
        "image/jpeg",
    );
    Ok(())
}

#[laravel::test]
fn media_type_format() -> laravel::Result<()> {
    assert_response(
        &ImageResponseFactory::make(&red_image(), MediaType::ImageGif, EncoderOptions::new())?,
        "image/gif",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), MediaType::ImageJpeg, EncoderOptions::new())?,
        "image/jpeg",
    );
    Ok(())
}

#[laravel::test]
fn file_extension_format() -> laravel::Result<()> {
    assert_response(
        &ImageResponseFactory::make(&red_image(), FileExtension::Gif, EncoderOptions::new())?,
        "image/gif",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), FileExtension::Jpg, EncoderOptions::new())?,
        "image/jpeg",
    );
    assert_response(
        &ImageResponseFactory::make(&gif_image(), FileExtension::Jpeg, EncoderOptions::new())?,
        "image/jpeg",
    );
    Ok(())
}

#[laravel::test]
fn unknown_format() {
    let result = ImageResponseFactory::make(&red_image(), "unknown", EncoderOptions::new());
    assert!(matches!(result, Err(ImageError::InvalidArgument(_))));
}

#[laravel::test]
fn with_encoder_options() -> laravel::Result<()> {
    let response = ImageResponseFactory::make(&red_image(), Format::Jpeg, EncoderOptions::new().quality(10))?;
    assert_response(&response, "image/jpeg");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_response_helper_serves_the_encoded_image(app: Application) {
    let response = app.get("/image").await;
    response.assert_ok().assert_header("content-type", "image/gif");
    assert!(response.text().starts_with("GIF8"));

    let response = app.get("/image/webp").await;
    response.assert_ok().assert_header("content-type", "image/webp");
    assert!(response.text().starts_with("RIFF"));
}

#[laravel::test(app = create)]
async fn encoded_images_can_be_stored_on_a_disk(_app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("local")?;
    let image = Image::decode(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test.jpg"))?;
    laravel::storage::put(
        "images/test.png",
        image.encode_using_file_extension("png", EncoderOptions::new())?,
    )
    .await?;
    disk.assert_exists("images/test.png").await;

    let stored = Image::decode(laravel::storage::get("images/test.png").await?)?;
    assert_eq!(stored.origin().media_type(), "image/png");
    assert_eq!((stored.width(), stored.height()), (320, 240));
    Ok(())
}
