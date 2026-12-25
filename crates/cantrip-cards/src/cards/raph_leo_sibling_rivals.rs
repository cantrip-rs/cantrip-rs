use cantrip_api::*;
use cantrip_mechanics::{effects, history::first_combat_phase_of_the_turn, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::untap_targets_and_add_a_combat_phase,
        "Whenever Raph & Leo attack, if it's the first combat phase of the turn, untap one or two target attacking creatures. After this phase, there is an additional combat phase.",
    )
    .targets(&[targets::ATTACKING_CREATURE.between(1, 2)])
    .condition(first_combat_phase_of_the_turn)],
    ..oracle::RAPH_LEO_SIBLING_RIVALS
};
