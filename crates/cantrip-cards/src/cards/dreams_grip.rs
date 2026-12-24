use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode has its own target (CR 700.2c). Entwined, the tap happens first, then the untap (CR 702.42b), and a target no
/// longer legal takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::tap_targets, "Tap target permanent.").targets(&[targets::PERMANENT]),
    mode(effects::untap_targets, "Untap target permanent.").targets(&[targets::PERMANENT]),
]);

/// "Entwine {1}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {1} (choose both)"],
    ..oracle::DREAMS_GRIP
};
