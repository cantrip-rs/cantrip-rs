use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::each_player_draws_then_discards_a_card,
        "{T}: Each player draws a card, then discards a card.",
    )],
    ..oracle::LORE_BROKER
};
