use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: Destroy target attacking creature." (CR 602.2, 701.8, 508.1): the tap and the sacrifice are paid as
/// the ability is activated; the target is an attacking creature, whoever controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), effects::destroy_first_target, "{T}, Sacrifice this creature: Destroy target attacking creature.")
        .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::MINE_BEARER
};
