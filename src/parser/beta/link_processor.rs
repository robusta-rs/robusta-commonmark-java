use crate::parser::InlineParserContext;

use super::{LinkInfo, LinkResult, Scanner};

/// An interface to decide how links/images are handled.
///
/// Implementations need to be registered with a parser via
/// [`Builder::link_processor`](crate::parser::Builder::link_processor). Then, when inline parsing is run, each parsed
/// link/image is passed to the processor. This includes links like these:
///
/// ```markdown
/// [text](destination)
/// [text]
/// [text][]
/// [text][label]
/// ```
///
/// And images:
///
/// ```markdown
/// ![text](destination)
/// ![text]
/// ![text][]
/// ![text][label]
/// ```
///
/// See [`LinkInfo`] for accessing various parts of the parsed link/image.
///
/// The processor can then inspect the link/image and decide what to do with it by returning the appropriate
/// [`LinkResult`]. If it returns [`LinkResult::none`], the next registered processor is tried. If none of them apply,
/// the link is handled as it normally would.
pub trait LinkProcessor: Send + Sync {
    /// Decides what to do with the link/image, e.g. do nothing (try the next processor), wrap the text in a node, or
    /// replace the link/image with a node.
    ///
    /// `scanner` is at the current position after the parsed link/image.
    fn process<'a>(
        &self,
        link_info: &dyn LinkInfo<'a>,
        scanner: &mut Scanner<'a>,
        context: &dyn InlineParserContext<'a>,
    ) -> Option<LinkResult<'a>>;
}
