pub fn blur_image(data: Vec<u8>, px: f32) -> iced::widget::image::Handle {
    let raw_handle = iced::widget::image::Handle::from_bytes(data.clone());

    match image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format() {
        Ok(reader) => match reader.decode() {
            Ok(img) => {
                let blurred_img = img.blur(px);
                let width = blurred_img.width();
                let height = blurred_img.height();
                let rgba_bytes = blurred_img.to_rgba8().into_raw();

                iced::widget::image::Handle::from_rgba(width, height, rgba_bytes)
            }
            Err(_) => raw_handle.clone(),
        },
        Err(_) => raw_handle.clone(),
    }
}
