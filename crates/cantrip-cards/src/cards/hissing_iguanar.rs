use cantrip_api::*;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, you may have this creature deal 1 damage to target player or planeswalker." (CR 603.2c, 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_DIES,
        effects::may_have_this_deal_n_damage_to_target::<1>,
        "Whenever another creature dies, you may have this creature deal 1 damage to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::HISSING_IGUANAR
};
