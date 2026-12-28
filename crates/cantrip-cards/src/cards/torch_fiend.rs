use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, Sacrifice this creature: Destroy target artifact." (CR 602.2, 701.8, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(SACRIFICE_THIS), effects::destroy_first_target, "{R}, Sacrifice this creature: Destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::TORCH_FIEND
};
