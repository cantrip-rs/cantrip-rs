use cantrip_api::*;
use cantrip_mechanics::prevention::{self, combat_damage_to_this};
use cantrip_oracle as oracle;

/// "... prevent that damage and exile that many cards from the top of your library" (CR 615.5): as many cards as the combat damage
/// prevented, all of it one exile of the top of the ability's controller's library (CR 406.2).
fn exile_that_many_from_top(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let count = prevention::that_much(damage);
    vec![Together::ExileFromTop { player: asker.controller, count }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents combat damage and exiles that many cards from the top of your library",
        applies: combat_damage_to_this,
        amount: PreventionAmount::All,
        then: Some(exile_that_many_from_top),
    }],
    ..oracle::GLOOM_SURGEON
};
