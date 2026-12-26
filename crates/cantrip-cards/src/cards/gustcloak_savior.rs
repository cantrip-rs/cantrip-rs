use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Gustcloak Savior is one of the creatures you control.
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
        effects::you_may_untap_it_and_remove_it_from_combat,
        "Whenever a creature you control becomes blocked, you may untap that creature and remove it from combat.",
    )],
    ..oracle::GUSTCLOAK_SAVIOR
};
