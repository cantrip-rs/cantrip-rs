use cantrip_api::*;
use cantrip_mechanics::flanking;
use cantrip_oracle as oracle;

/// "Creatures your opponents control without flying or reach can't block creatures with power 2 or less" (CR 509.1b): asked of each
/// possible block; a blocker the source's controller controls, or one with flying or reach, may block, and so may any blocker
/// of an attacker whose power is greater than 2. An attacker with no power has power 0, so it is not blocked by the rest.
fn opponents_creatures_without_flying_or_reach_cant_block_power_two_or_less(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.controller(blocker) == q.controller(source)
        || q.chars(blocker).has(Keyword::Flying)
        || q.chars(blocker).has(Keyword::Reach)
        || q.chars(attacker).power.is_some_and(|power| power > 2)
}

pub static CARD: CardDef = CardDef {
    block_rules: &[opponents_creatures_without_flying_or_reach_cant_block_power_two_or_less],
    abilities: &[flanking::TRIGGER],
    ..oracle::SIDAR_KONDO_OF_JAMURAA
};
