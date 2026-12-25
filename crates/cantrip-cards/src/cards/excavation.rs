use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::land)),
        effects::draw_a_card,
        "{1}, Sacrifice a land: Draw a card. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::EXCAVATION
};
