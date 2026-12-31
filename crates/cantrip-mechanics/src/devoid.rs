//! Devoid (CR 702.114a): "This object is colorless." A characteristic-defining ability, so it holds in every zone.
//! Sowing Mycospawn prints it.
//!
//! The oracle build reads it from the card's text (`CardDef::devoid`), and the card is colorless by it; whether an object has it is
//! `Keyword::Devoid` of its characteristics, asked by `has` and never by its colors. A card's file needs nothing for it.

use cantrip_api::*;

/// Colorless, whatever its mana cost: what a card with devoid may give as its `colors`, which `CardDef::devoid` says already.
pub const COLORS: Option<ColorSet> = Some(ColorSet::NONE);
