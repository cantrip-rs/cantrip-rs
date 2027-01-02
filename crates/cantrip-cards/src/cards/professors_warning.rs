use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): a +1/+1 counter, or indestructible until end of turn (CR 702.12b).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_gains_indestructible, "Target creature gains indestructible until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PROFESSORS_WARNING };
