use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature can't be blocked except by creatures with flying or reach." (CR 509.1b): a rule of the Aura's about the
/// creature.
fn only_flying_or_reach_may_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let keywords = q.chars(blocker).keywords;
    q.state().obj(source).attached_to != Some(attacker) || keywords.has(Keyword::Flying) || keywords.has(Keyword::Reach)
}

/// "... can't be the target of spells or abilities your opponents control." (CR 601.2c, 602.2b): "your" is this Aura's
/// controller, whoever controls the creature. No hexproof (the ruling), so what ignores hexproof does not lift it, and the
/// creature's own controller's opponents may not be this Aura's.
fn controlled_by_an_opponent(q: &dyn LayerQuery, source: ObjectId, by: &Asker, _: &Chars) -> bool {
    by.controller != q.controller(source)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[only_flying_or_reach_may_block],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(controlled_by_an_opponent), applies: attach::attached_to_source }],
    ..oracle::CANOPY_COVER
};
