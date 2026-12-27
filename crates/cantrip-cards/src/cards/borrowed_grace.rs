use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::escalate;
use cantrip_oracle as oracle;

/// Escalate (CR 702.120): {1}{W} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(effects::creatures_you_control_get::<2, 0>, "Creatures you control get +2/+0 until end of turn."),
    mode(effects::creatures_you_control_get::<0, 2>, "Creatures you control get +0/+2 until end of turn."),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{1}{W}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BORROWED_GRACE };
