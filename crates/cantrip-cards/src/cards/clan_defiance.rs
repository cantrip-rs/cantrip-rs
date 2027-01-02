use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or more" (CR 700.2): each mode has its own target (CR 700.2c), X is the one announced for the spell (CR 107.3), and
/// the modes chosen are followed in printed order (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target_x, "Clan Defiance deals X damage to target creature with flying.").targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::damage_first_target_x, "Clan Defiance deals X damage to target creature without flying.")
        .targets(&[targets::CREATURE_WITHOUT_FLYING]),
    mode(effects::damage_first_target_x, "Clan Defiance deals X damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
])
.choose(1, 3);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLAN_DEFIANCE };
