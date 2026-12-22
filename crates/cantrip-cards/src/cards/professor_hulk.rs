use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::draw_that_many,
        "Whenever Professor Hulk deals combat damage to a player, draw that many cards.",
    )
    .damage_amount(),
    ],
    ..oracle::PROFESSOR_HULK
};
