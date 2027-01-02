use cantrip_api::*;
use cantrip_mechanics::{TAP_AN_UNTAPPED_CREATURE, tokens};
use cantrip_oracle as oracle;

/// "{1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token." (CR 118.3, 111.1): the creature
/// tapped is chosen as part of the cost, summoning sick or not (CR 302.6); the Saproling is made as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}").and(TAP_AN_UNTAPPED_CREATURE),
        tokens::create_a_saproling,
        "{1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token.",
    )],
    ..oracle::SELESNYA_EVANGEL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
