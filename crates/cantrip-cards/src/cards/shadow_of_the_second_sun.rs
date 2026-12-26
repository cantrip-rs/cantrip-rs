use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, |q, source, event| triggers::enchanted_players_step(q, source, event, Step::PostcombatMain)),
        effects::an_additional_beginning_phase,
        "At the beginning of each of enchanted player's postcombat main phases, there is an additional beginning phase after this phase.",
    )],
    ..oracle::SHADOW_OF_THE_SECOND_SUN
};
