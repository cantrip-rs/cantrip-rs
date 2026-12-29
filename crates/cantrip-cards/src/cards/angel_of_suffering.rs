use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "... prevent that damage and mill twice that many cards" (CR 615.1, 615.5): "that many" is the damage that would
/// have been dealt, so the cards are milled for damage that can't be prevented too (CR 615.12).
fn mill_twice_that_many(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    vec![Together::Mill { player: asker.controller, count: 2 * prevention::that_much(damage) }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to you, and you mill twice that many cards",
        then: Some(mill_twice_that_many),
        ..prevention::ALL_DAMAGE_TO_YOU
    }],
    ..oracle::ANGEL_OF_SUFFERING
};
