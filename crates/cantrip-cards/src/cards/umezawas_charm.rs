use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — • Target creature gets +2/+2 until end of turn." (CR 700.2): one mode is chosen as the spell is cast, and its target is
/// chosen with it (CR 601.2c). The pump lasts until end of turn (CR 611.2a).
/// "• Target creature gets -1/-1 until end of turn." (CR 700.2): the same shape as the pump, with the smaller change.
/// "• You gain 2 life." (CR 700.2): a mode with no target.
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<2, 2>, "Target creature gets +2/+2 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_gets::<-1, -1>, "Target creature gets -1/-1 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::UMEZAWAS_CHARM };
