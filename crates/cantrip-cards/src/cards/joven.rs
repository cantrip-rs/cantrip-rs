use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}{R}{R}, {T}: Destroy target noncreature artifact." (CR 602.2, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}{R}{R}").and(TAP), effects::destroy_first_target, "{R}{R}{R}, {T}: Destroy target noncreature artifact.")
        .targets(&[targets::NONCREATURE_ARTIFACT])],
    ..oracle::JOVEN
};
