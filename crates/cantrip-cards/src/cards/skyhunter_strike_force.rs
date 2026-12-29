use cantrip_api::*;
use cantrip_mechanics::{melee, statics};
use cantrip_oracle as oracle;

/// "As long as you control your commander, other creatures you control" (CR 903.3d, 613.1f): `statics::other_creatures_you_control`
/// while `statics::you_control_your_commander_in_layers`.
fn other_creatures_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[melee::TRIGGER],
    delayed: &[melee::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_while_you_control_your_commander,
        statics::grant_delayed_ability,
        "Lieutenant — As long as you control your commander, other creatures you control have melee.",
    )],
    ..oracle::SKYHUNTER_STRIKE_FORCE
};
