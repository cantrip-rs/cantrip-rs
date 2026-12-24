use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::you_may_untap_it_and_remove_it_from_combat,
        "Whenever this creature becomes blocked, you may untap it and remove it from combat.",
    )],
    ..oracle::GUSTCLOAK_SKIRMISHER
};
