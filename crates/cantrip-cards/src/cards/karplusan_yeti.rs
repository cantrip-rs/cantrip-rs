use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, fight::this_and_first_target_bite_each_other, "{T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::KARPLUSAN_YETI
};
