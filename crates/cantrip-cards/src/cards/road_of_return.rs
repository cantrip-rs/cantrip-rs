use cantrip_api::*;
use cantrip_mechanics::{commander, effects, entwine, targets};
use cantrip_oracle as oracle;

/// Only the first mode has a target (CR 700.2c). Entwined, the graveyard card comes back first (CR 702.42b); with that one target
/// illegal the whole spell doesn't resolve, and the commander stays in the command zone (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::return_first_target_to_hand, "Return target permanent card from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
    mode(commander::return_your_commander_to_hand, "Put your commander into your hand from the command zone."),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::ROAD_OF_RETURN
};
