//! Complete production decoder dependency for the synthetic command fixture.
#[path = "custom_icon_images.rs"]
mod images;
#[path = "custom_icon_metafiles.rs"]
mod metafiles;

pub fn recognizes(bytes: &[u8]) -> bool {
    metafiles::recognizes(bytes)
}

pub fn decode(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    metafiles::decode(bytes)
}
