use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<3, 3>, "Target creature gets +3/+3 until end of turn.").targets(&[targets::CREATURE]),
    mode(
        effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof]).0 }>,
        "Permanents you control gain hexproof until end of turn.",
    ),
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SIMIC_CHARM };
