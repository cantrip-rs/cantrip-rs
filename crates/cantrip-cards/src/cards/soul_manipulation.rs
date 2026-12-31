use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both - Counter target creature spell. / Return target creature card from your graveyard to your hand." (CR 700.2d,
/// 701.6a, 608.2b): both targets are chosen at once, and either one gone leaves the other mode to happen.
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target creature spell.").targets(&[targets::CREATURE_SPELL]),
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SOUL_MANIPULATION };
