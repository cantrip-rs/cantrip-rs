use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::tap_targets, "Distract the Guard \u{2014} Tap target creature.").targets(&[targets::CREATURE]),
    mode(
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof]).0 }>,
        "Hide \u{2014} Target creature you control gains hexproof until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_SEE_A_GUARD_APPROACH };
