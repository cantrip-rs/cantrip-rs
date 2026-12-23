use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{combat, disturb, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature can't be blocked as long as it's attacking alone" (CR 509.1b, 506.5): a rule of the Aura's about the
/// creature it is attached to, not an ability that creature has (it says no "has").
fn enchanted_creature_cant_be_blocked_while_attacking_alone(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(attacker) || !targets::attacking_alone(q, attacker)
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[enchanted_creature_cant_be_blocked_while_attacking_alone],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::GUTTER_SHORTCUT
};

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::this_cant_be_blocked_while_attacking_alone],
    ways: &[disturb::way(cost("{3}{U}"), "Disturb {3}{U}")],
    back: Some(&BACK),
    ..oracle::GUTTER_SKULKER
};
