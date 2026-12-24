use cantrip_api::*;
use cantrip_mechanics::{targets, text_change};
use cantrip_oracle as oracle;

/// "Change the text of target spell or permanent by replacing all instances of one basic land type with another. (For
/// example, you may change "swampwalk" to "plainswalk." This effect lasts indefinitely.)" (CR 612.2)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL_OR_PERMANENT], text_change::replace_a_basic_land_type_of_target), ..oracle::MAGICAL_HACK };
