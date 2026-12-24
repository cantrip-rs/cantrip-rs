use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "{T}: Each creature attacks this turn if able." (CR 611.2c).
fn lasting_rule_0(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            lasting_rules::lasting_rule_this_turn,
            "{T}: Each creature attacks this turn if able.",
        ),
    ],
    lasting_rules: &[
        LastingRule {
            text: "Each creature attacks this turn if able.",
            rule: LastingRuleKind::MustAttack,
            applies: lasting_rule_0,
        },
    ],
    ..oracle::GOBLIN_DIPLOMATS
};
