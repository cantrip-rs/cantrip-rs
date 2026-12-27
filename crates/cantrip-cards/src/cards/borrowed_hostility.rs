use cantrip_api::*;
use cantrip_mechanics::{effects, escalate, targets};
use cantrip_oracle as oracle;

/// Escalate (CR 702.120): {3} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(effects::target_creature_gets::<3, 0>, "Target creature gets +3/+0 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::first_target_gains_first_strike, "Target creature gains first strike until end of turn.").targets(&[targets::CREATURE]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{3}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BORROWED_HOSTILITY };
