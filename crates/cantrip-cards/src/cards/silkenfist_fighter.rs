use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::untap_self,
        "Whenever this creature becomes blocked, untap it.",
    )],
    ..oracle::SILKENFIST_FIGHTER
};
