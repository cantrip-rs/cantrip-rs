use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put target enchantment on top of its owner's library." (CR 115.1a, 400.3): it goes to its owner's library, whoever controls
/// it, and is the top card there.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], effects::put_first_target_on_top_of_library),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::AURA_EXTRACTION
};
