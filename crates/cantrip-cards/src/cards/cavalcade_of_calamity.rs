use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_you_control_attacks_with_power_at_most::<1>),
        combat::creature_deals_to_what_it_attacks,
        "Whenever a creature you control with power 1 or less attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking.",
    )],
    ..oracle::CAVALCADE_OF_CALAMITY
};
