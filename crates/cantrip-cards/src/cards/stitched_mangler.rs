use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1d)
    enters: Some(mana::enters_tapped),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_and_keep_tapped,
        "When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::STITCHED_MANGLER
};
