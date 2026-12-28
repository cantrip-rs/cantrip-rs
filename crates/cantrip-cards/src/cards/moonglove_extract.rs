use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this artifact: It deals 2 damage to any target." The sacrifice is the cost (CR 602.2, 701.21), so the artifact is
/// gone before the ability resolves; the damage comes from it as it last was on the battlefield (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::damage_first_target::<2>, "Sacrifice this artifact: It deals 2 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::MOONGLOVE_EXTRACT
};
