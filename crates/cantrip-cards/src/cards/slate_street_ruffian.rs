use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::defending_player_discards_a_card,
        "Whenever this creature becomes blocked, defending player discards a card.",
    )],
    ..oracle::SLATE_STREET_RUFFIAN
};
