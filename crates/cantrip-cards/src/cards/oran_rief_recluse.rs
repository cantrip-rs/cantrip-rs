use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, if it was kicked, destroy target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])
    .condition(was_kicked)],
    ..oracle::ORAN_RIEF_RECLUSE
};
