use cantrip_api::*;
use cantrip_mechanics::{prevention, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Combat damage "that other creatures would deal" (CR 615.1): the effect is about this creature (`this`), whose own combat
/// damage is dealt. Only attacking and blocking creatures deal combat damage (CR 510.1), so every other source is a creature.
fn combat_damage_by_others(_: &dyn Query, _: &Asker, this: ObjectId, d: &DamageEvent) -> bool {
    d.combat && d.source != this
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| {
            prevention::all_combat_damage_this_turn(g, item, 0);
            Ok(())
        },
        "When this creature enters, prevent all combat damage that other creatures would deal this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage by other creatures",
        applies: combat_damage_by_others,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that other creatures would deal this turn.")
    }],
    ..oracle::HAZE_FROG
};
