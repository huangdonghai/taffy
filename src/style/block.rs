//! Style types for Block layout
use crate::style::{AlignContent, AlignItems, AlignSelf};
use crate::{CoreStyle, Style};

/// The set of styles required for a Block layout container
pub trait BlockContainerStyle: CoreStyle {
    /// Defines which row in the grid the item should start and end at
    #[inline(always)]
    fn text_align(&self) -> TextAlign {
        Style::<Self::CustomIdent>::DEFAULT.text_align
    }

    /// How children of this block container are aligned in the block (cross) axis
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        Style::<Self::CustomIdent>::DEFAULT.align_content
    }

    /// The default inline-axis alignment of this block container's children (`justify-items`).
    /// Out-of-flow children with `justify-self: auto` are aligned within their static-position
    /// rectangle according to this value.
    #[inline(always)]
    fn justify_items(&self) -> AlignItems {
        Style::<Self::CustomIdent>::DEFAULT.justify_items
    }

    /// The box's own `page` name, as a hash. `None` is `page: auto`.
    #[inline(always)]
    fn page_name(&self) -> Option<u64> {
        None
    }
}

/// The set of styles required for a Block layout item (child of a Block container)
pub trait BlockItemStyle: CoreStyle {
    /// Whether the item is a table. Table children are handled specially in block layout.
    #[inline(always)]
    fn is_table(&self) -> bool {
        false
    }

    /// How an out-of-flow (absolutely positioned) child is aligned in the block axis of its
    /// static-position rectangle (`align-self`). `None` corresponds to `normal`/`auto`.
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        None
    }

    /// How an out-of-flow (absolutely positioned) child is aligned in the inline axis of its
    /// static-position rectangle (`justify-self`). `None` corresponds to `normal`/`auto`.
    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        None
    }

    /// The `align-content` of the item (if it is itself a block container). A non-`normal`
    /// value makes the item establish an independent formatting context, so that it is laid
    /// out next to (rather than underneath) floats and does not collapse margins with its
    /// parent (<https://www.w3.org/TR/css-align-3/#distribution-block>).
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        AlignContent::NORMAL
    }

    /// Whether the item is a floated
    #[cfg(feature = "float_layout")]
    #[inline(always)]
    fn float(&self) -> super::Float {
        super::Float::None
    }

    /// Whether the item is a floated
    #[cfg(feature = "float_layout")]
    #[inline(always)]
    fn clear(&self) -> super::Clear {
        super::Clear::None
    }

    /// The item's `break-before` value.
    #[inline(always)]
    fn break_before(&self) -> BreakBetween {
        BreakBetween::Auto
    }

    /// The item's `break-after` value.
    #[inline(always)]
    fn break_after(&self) -> BreakBetween {
        BreakBetween::Auto
    }

    /// Whether `break-inside` forbids splitting this item across fragmentainers.
    #[inline(always)]
    fn avoid_break_inside(&self) -> bool {
        false
    }

    /// The item's own `page` name, as a hash. `None` is `page: auto`.
    #[inline(always)]
    fn page_name(&self) -> Option<u64> {
        None
    }

    /// Whether this item holds content whose page name is the one it declares: an inline root
    /// or a replaced element. A wrapper's own name applies to its descendants' content instead.
    #[inline(always)]
    fn names_page(&self) -> bool {
        false
    }
}

/// A `break-before`/`break-after` value, mirroring CSS Fragmentation 3.
///
/// Taffy only needs the distinction between no break, a forced break (and which side of a page
/// spread it asks for), and an avoided break; the style wrapper maps the computed value onto it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BreakBetween {
    /// No break.
    #[default]
    Auto,
    /// A forced break.
    Always,
    /// A forced page break.
    Page,
    /// A forced break to the next left page.
    Left,
    /// A forced break to the next right page.
    Right,
    /// A forced column break.
    Column,
    /// A forced region break.
    Region,
    /// Avoid a break here.
    Avoid,
    /// Avoid a column break here.
    AvoidColumn,
    /// Avoid a region break here.
    AvoidRegion,
}

impl BreakBetween {
    /// Whether this value demands a break regardless of the available space.
    #[inline]
    pub fn is_forced(self) -> bool {
        matches!(
            self,
            Self::Always | Self::Page | Self::Left | Self::Right | Self::Column | Self::Region
        )
    }
}

/// Used by block layout to implement the legacy behaviour of `<center>` and `<div align="left | right | center">`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TextAlign {
    /// No special legacy text align behaviour.
    #[default]
    Auto,
    /// Corresponds to `-webkit-left` or `-moz-left` in browsers
    LegacyLeft,
    /// Corresponds to `-webkit-right` or `-moz-right` in browsers
    LegacyRight,
    /// Corresponds to `-webkit-center` or `-moz-center` in browsers
    LegacyCenter,
}

#[cfg(feature = "parse")]
crate::util::parse::impl_parse_for_keyword_enum!(TextAlign,
    "auto" => Auto,
    "-webkit-left" => LegacyLeft,
    "-webkit-right" => LegacyRight,
    "-webkit-center" => LegacyCenter,
);
