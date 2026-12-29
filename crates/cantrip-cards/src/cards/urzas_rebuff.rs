use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Choose one (CR 700.2): counter target spell, or "Tap up to two target creatures" (CR 115.1d, 701.26a).
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    mode(effects::tap_targets, "Tap up to two target creatures.").targets(&[targets::CREATURE.between(0, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::URZAS_REBUFF };
