use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both" (CR 700.2): the modes are carried out in the printed order (CR 608.2c). A target that is illegal on
/// resolution is not affected, and the other mode still happens. Each mode has its own target, chosen when the spell is cast.
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target creature spell.").targets(&[targets::CREATURE_SPELL]),
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SOUL_MANIPULATION };
