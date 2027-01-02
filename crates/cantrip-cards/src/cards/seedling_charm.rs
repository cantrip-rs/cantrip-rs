use cantrip_api::*;
use cantrip_mechanics::{attach, effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target green creature" (CR 115.1): a creature that is green, whoever controls it.
const GREEN_CREATURE: TargetSpec = targets::creature_of_color::<{ Color::Green as u8 }>();

/// "Choose one" (CR 700.2): the Aura's return, the regeneration and the trample, each its own mode.
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target Aura attached to a creature to its owner's hand.")
        .targets(&[attach::AURA_ATTACHED_TO_A_CREATURE]),
    mode(regenerate::target_effect, "Regenerate target green creature.").targets(&[GREEN_CREATURE]),
    mode(
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Target creature gains trample until end of turn.",
    )
    .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::SEEDLING_CHARM
};
