use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{T}: Prevent the next 2 damage that would be dealt to any target this turn. Threshold — {T}: Prevent the next 4 damage that
/// would be dealt to any target this turn. Activate only if there are seven or more cards in your graveyard." (CR 615.7, 602.5):
/// each ability taps the Healer as its cost, and the threshold one is limited by the condition on activation. Both make
/// their shield from the one granted prevention, whose text is the words the two share.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, prevention::prevent_the_next_damage_to_first_target::<2>, "{T}: Prevent the next 2 damage that would be dealt to any target this turn.")
            .targets(&[targets::ANY]),
        ability(
            TAP,
            prevention::prevent_the_next_damage_to_first_target::<4>,
            "Threshold \u{2014} {T}: Prevent the next 4 damage that would be dealt to any target this turn. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::ANY])
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("damage that would be dealt to any target this turn")],
    ..oracle::HALLOWED_HEALER
};
