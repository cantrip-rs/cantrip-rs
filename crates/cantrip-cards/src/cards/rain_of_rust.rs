use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode has its own target (CR 700.2c). Entwined, the artifact is destroyed first (CR 702.42b), and a target no longer
/// legal takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target land.").targets(&[targets::LAND]),
]);

/// "Entwine {3}{R}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{3}{R}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {3}{R} (choose both)"],
    ..oracle::RAIN_OF_RUST
};
