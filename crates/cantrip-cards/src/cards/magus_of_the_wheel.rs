use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(TAP).and(SACRIFICE_THIS),
        effects::each_player_discards_hand_then_draws_seven,
        "{1}{R}, {T}, Sacrifice this creature: Each player discards their hand, then draws seven cards.",
    )],
    ..oracle::MAGUS_OF_THE_WHEEL
};
