use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Pay 1 life, Sacrifice another creature: Create a Treasure token." (CR 602.2, 119.4, 701.21): both are costs, paid as
/// the ability is activated, with no mana; "another" leaves this creature out of what can be sacrificed.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        life(1).and(sacrifice(1, targets::filters::another_creature)),
        tokens::create_a_treasure,
        "Pay 1 life, Sacrifice another creature: Create a Treasure token.",
    )],
    ..oracle::WARREN_SOULTRADER
};
