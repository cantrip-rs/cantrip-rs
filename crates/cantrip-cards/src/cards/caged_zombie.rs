use cantrip_api::*;
use cantrip_mechanics::{effects, history::a_creature_died_this_turn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP),
        effects::each_opponent_loses_2_life,
        "{1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died this turn.",
    )
    .condition(a_creature_died_this_turn)],
    ..oracle::CAGED_ZOMBIE
};
