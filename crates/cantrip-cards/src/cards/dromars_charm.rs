use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): gain 5 life; counter target spell (CR 701.6); target creature gets -2/-2 until end of turn.
static MODAL: ModalDef = modes(&[
    mode(effects::gain_life_amount::<5>, "You gain 5 life."),
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    mode(effects::target_creature_gets::<-2, -2>, "Target creature gets -2/-2 until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DROMARS_CHARM };
