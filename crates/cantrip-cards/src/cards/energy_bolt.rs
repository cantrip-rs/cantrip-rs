use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — Energy Bolt deals X damage to target player or planeswalker; or target player gains X life." (CR 700.2, 107.3):
/// X is the value announced as the spell is cast, whichever mode is chosen.
static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target_x, "Energy Bolt deals X damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
    mode(effects::target_player_gains_x_life, "Target player gains X life.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ENERGY_BOLT };
