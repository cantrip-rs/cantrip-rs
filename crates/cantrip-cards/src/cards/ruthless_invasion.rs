use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Nonartifact creatures can't block this turn." (CR 509.1b, 611.2c): a rule about each nonartifact creature, as the lasting rule
/// of the card (index 0), so a creature that arrives later is one too.
fn nonartifact_creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && !q.chars(id).is(CardType::Artifact)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule { text: "Nonartifact creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: nonartifact_creatures }],
    ..oracle::RUTHLESS_INVASION
};
