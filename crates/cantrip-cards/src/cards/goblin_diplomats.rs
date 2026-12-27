use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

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
            applies: lasting_rules::every_creature,
        },
    ],
    ..oracle::GOBLIN_DIPLOMATS
};
