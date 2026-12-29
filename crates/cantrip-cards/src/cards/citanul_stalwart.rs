use cantrip_api::*;
use cantrip_mechanics::{card_types, untapped_you_control};
use cantrip_oracle as oracle;

/// "{T}, Tap an untapped artifact or creature you control: Add one mana of any color." (CR 605.1a, 602.2b): tapping another permanent
/// is part of the cost, so it is still a mana ability. The Stalwart is tapped by its own {T}, so it cannot be the other permanent.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(Cost::tap_untapped(1, untapped_you_control::<{ card_types(&[CardType::Artifact, CardType::Creature]) }>)),
        add_any_color(1),
        "{T}, Tap an untapped artifact or creature you control: Add one mana of any color.",
    )],
    ..oracle::CITANUL_STALWART
};
