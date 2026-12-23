use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Gate you control: This enchantment deals 1 damage to each opponent." The cost taps one untapped permanent
/// you control with the Gate subtype (CR 602.2b, 118.3), and the damage is one event for each opponent still in the game
/// (CR 120.2, 102.2).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Gate) }>),
        effects::damage_each_opponent_n::<1>,
        "Tap an untapped Gate you control: This enchantment deals 1 damage to each opponent.",
    )],
    ..oracle::CRACKLING_PERIMETER
};
