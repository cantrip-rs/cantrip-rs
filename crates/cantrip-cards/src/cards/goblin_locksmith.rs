use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Creatures with defender" (CR 611.2c, 702.3), asked as the rule is read: one that gains defender or enters later is one too.
fn creatures_with_defender(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).keywords.has(Keyword::Defender)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        lasting_rules::lasting_rule_this_turn,
        "Whenever this creature attacks, creatures with defender can't block this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures with defender can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_with_defender,
    }],
    ..oracle::GOBLIN_LOCKSMITH
};
