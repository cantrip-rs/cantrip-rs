use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode has its own target (CR 700.2c). Entwined, the creature is dealt its damage first (CR 702.42b), and a target no longer legal
/// takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::damage_first_target::<3>, "Barbed Lightning deals 3 damage to target creature.").targets(&[targets::CREATURE]),
    mode(effects::damage_first_target::<3>, "Barbed Lightning deals 3 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::BARBED_LIGHTNING
};
