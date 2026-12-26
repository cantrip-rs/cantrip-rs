use cantrip_api::*;
use cantrip_mechanics::{an_opponents_upkeep, lasting_rules};
use cantrip_oracle as oracle;

/// "Creatures can't attack this turn." (CR 611.2c).
fn lasting_rule_0(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    cast_only_if: Some(an_opponents_upkeep),
    lasting_rules: &[
        LastingRule {
            text: "Creatures can't attack this turn.",
            rule: LastingRuleKind::CantAttack,
            applies: lasting_rule_0,
        },
    ],
    ..oracle::FESTIVAL
};
