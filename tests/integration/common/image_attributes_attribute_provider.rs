//! What the ported tests need of commonmark-java's `ImageAttributesAttributeProvider`, which the port leaves out.

use indexmap::IndexMap;
use robusta_commonmark_java::{ext::image::attributes::ImageAttributes, node::Node};

use super::nodes::{as_custom, find};

pub fn set_attributes<'a>(image: &'a Node<'a>, attributes: &mut IndexMap<String, String>) {
    if let Some(image_attributes) = find(image, as_custom::<ImageAttributes>) {
        attributes.extend(image_attributes.get_attributes().clone());
    }
}
