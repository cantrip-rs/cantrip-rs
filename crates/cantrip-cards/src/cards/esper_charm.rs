use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — • Destroy target enchantment. • Draw two cards. • Target player discards two cards." (CR 700.2): the mode is
/// chosen as the spell is cast, and only a mode with a legal target can be chosen (2008-10-01 ruling); the other modes are not
/// there once one is chosen.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(|g, item| effects::draw(g, item, 2), "Draw two cards."),
    mode(effects::target_player_discards::<2>, "Target player discards two cards.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ESPER_CHARM };
