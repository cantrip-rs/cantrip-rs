use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target nonland permanent to its owner's hand.")
        .targets(&[targets::NONLAND_PERMANENT]),
    mode(effects::return_first_target_to_hand, "Return target instant or sorcery card from your graveyard to your hand.")
        .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), rebound: true, ..oracle::FANTASTIC_ELASTICITY };
