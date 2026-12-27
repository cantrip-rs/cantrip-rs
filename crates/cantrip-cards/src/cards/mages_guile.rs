use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gains shroud until end of turn." (CR 702.18a, 611.2a): the creature, the spell's target, has shroud until the
/// turn ends; nothing happens if it is no longer a legal target as the spell resolves (CR 608.2b). Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Shroud]).0 }>),
    abilities: &[triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)")],
    ..oracle::MAGES_GUILE
};
