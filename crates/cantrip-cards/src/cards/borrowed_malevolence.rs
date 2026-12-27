use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::escalate;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Escalate (CR 702.120): {2} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(effects::target_creature_gets::<1, 1>, "Target creature gets +1/+1 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_gets::<-1, -1>, "Target creature gets -1/-1 until end of turn.").targets(&[targets::CREATURE]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{2}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BORROWED_MALEVOLENCE };
