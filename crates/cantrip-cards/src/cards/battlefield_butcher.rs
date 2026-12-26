use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP), effects::each_opponent_loses_2_life, "{5}, {T}: Each opponent loses 2 life. This ability costs {1} less to activate for each creature card in your graveyard.")
        .cost_change(cost_reduction::ability_cheaper_per_creature_card_in_your_graveyard)],
    ..oracle::BATTLEFIELD_BUTCHER
};
