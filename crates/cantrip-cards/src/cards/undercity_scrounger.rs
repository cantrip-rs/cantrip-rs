use cantrip_api::*;
use cantrip_mechanics::{history::a_creature_died_this_turn, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Activate only if a creature died this turn" (CR 700.4): the condition is read as the ability is activated, and it counts
        // a creature of either player's control that died (a noncreature permanent dying does not count).
        ability(TAP, tokens::create_a_treasure, "{T}: Create a Treasure token. Activate only if a creature died this turn.")
            .condition(a_creature_died_this_turn),
    ],
    ..oracle::UNDERCITY_SCROUNGER
};

/// The Treasure token the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
