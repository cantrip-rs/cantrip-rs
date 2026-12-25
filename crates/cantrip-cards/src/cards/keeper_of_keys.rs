use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, monarch, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "Creatures you control" of the rule: whatever is a creature you control as it is read, one that entered or became a creature after
/// this resolved included (CR 611.2c, the ruling).
fn creatures_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            YOUR_UPKEEP,
            lasting_rules::lasting_rule_this_turn,
            "At the beginning of your upkeep, if you're the monarch, creatures you control can't be blocked this turn.",
        )
        .condition(monarch::you_are_the_monarch),
    ],
    lasting_rules: &[LastingRule {
        text: "creatures you control can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: creatures_you_control,
    }],
    ..oracle::KEEPER_OF_KEYS
};
