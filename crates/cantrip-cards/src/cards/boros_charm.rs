use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<4>, "Boros Charm deals 4 damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
    mode(effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>, "Permanents you control gain indestructible until end of turn."),
    mode(effects::target_gains_double_strike, "Target creature gains double strike until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BOROS_CHARM };
