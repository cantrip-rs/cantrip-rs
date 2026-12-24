use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, prevention, targets};
use cantrip_oracle as oracle;

/// Each mode is a separate instruction (CR 700.2). Only the second has a target, a creature: a shield of 5 (CR 615.7), used up 1 for each 1
/// damage it prevents. Entwined, the life is gained first (CR 702.42b); with that one target illegal the whole spell doesn't
/// resolve, and no life is gained (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::gain_life_amount::<5>, "You gain 5 life."),
    mode(prevention::prevent_the_next_damage_to_first_target::<5>, "Prevent the next 5 damage that would be dealt to target creature this turn.")
        .targets(&[targets::CREATURE]),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 5 damage that would be dealt to target creature this turn.")],
    ..oracle::ABUNAS_CHANT
};
