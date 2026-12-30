use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both" (CR 700.2): the modes are carried out in the printed order (CR 608.2c). A target that is illegal on
/// resolution is not affected, and the other mode still happens.
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target enchantment card from your graveyard to your hand.")
        .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DAWN_TO_DUSK };
