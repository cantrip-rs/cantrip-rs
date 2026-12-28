use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::defending_player_mills::<3>,
        "Whenever this creature becomes blocked, defending player mills three cards.",
    )],
    ..oracle::FLINT_GOLEM
};
