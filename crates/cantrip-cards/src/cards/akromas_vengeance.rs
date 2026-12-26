use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Destroy all artifacts, creatures, and enchantments." (CR 701.8a): all of them at once, whoever controls them, with no
/// targets.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_artifacts_creatures_and_enchantments),
    abilities: &[triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)")],
    ..oracle::AKROMAS_VENGEANCE
};
