use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "Equipped creature can't be blocked by creatures with power 3 or less" (CR 509.1b): no "has", so a rule of the Equipment's, not an
/// ability the creature gains (CR 113.1a); a creature that loses all its abilities is still under it (CR 613.1f). A blocker with no
/// power can't block it either, as with the Wrecking Ball Arm rule.
fn power_over_three(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(attacker) || q.chars(blocker).power.is_some_and(|p| p > 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Equipped creature gets +3/+3.")],
    block_rules: &[power_over_three],
    ..oracle::SADDLE_OF_THE_CAVALIER
};
