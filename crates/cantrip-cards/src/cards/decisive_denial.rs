use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Choose one - Target creature you control fights target creature you don't control. - Counter target noncreature spell unless
/// its controller pays {3}." (CR 700.2, 701.14, 701.6a, 118.12a)
static MODAL: ModalDef = modes(&[
    mode(fight::first_target_fights_second, "Target creature you control fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
    mode(effects::counter_first_target_unless_pays::<3>, "Counter target noncreature spell unless its controller pays {3}.")
        .targets(&[targets::NONCREATURE_SPELL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DECISIVE_DENIAL };
