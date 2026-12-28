use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature can't be blocked except by creatures with flying or reach." (CR 509.1b): a rule of the Aura's about the
/// creature.
fn only_flying_or_reach_may_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let keywords = q.chars(blocker).keywords;
    q.state().obj(source).attached_to != Some(attacker) || keywords.has(Keyword::Flying) || keywords.has(Keyword::Reach)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[only_flying_or_reach_may_block],
    targeting_rules: &[attach::ENCHANTED_CANT_BE_TARGET_OF_YOUR_OPPONENTS],
    ..oracle::CANOPY_COVER
};
