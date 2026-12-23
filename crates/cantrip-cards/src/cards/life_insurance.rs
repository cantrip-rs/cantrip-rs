use cantrip_api::*;
use cantrip_mechanics::{extort, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature dies, you lose 1 life and create a Treasure token." (CR 700.4, 603.10a): any nontoken creature,
/// whoever controlled it; "you" is this enchantment's controller, and the life is lost, not damage dealt (CR 119.3).
/// `triggers::a_nontoken_creature_dies` is the trigger; `tokens::lose_one_life_and_create_a_treasure` does the rest.
pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::a_nontoken_creature_dies),
            |g, item| tokens::lose_one_life_and_create_a_treasure(g, item.controller),
            "Whenever a nontoken creature dies, you lose 1 life and create a Treasure token.",
        ),
    ],
    ..oracle::LIFE_INSURANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
