use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, triggers::THIS_ENTERS, you_have_delirium};
use cantrip_oracle as oracle;

/// "Creatures with power 2 or less" (CR 208.1, 611.2c), asked as the rule is read: a creature that enters or shrinks after the
/// ability resolved is one too, and one that has grown past 2 is one no more (the ruling).
fn creatures_with_power_two_or_less(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|power| power <= 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        lasting_rules::lasting_rule_this_turn,
        "Delirium \u{2014} When this creature enters, if there are four or more card types among cards in your graveyard, creatures with power 2 or less can't block this turn.",
    )
    .condition(you_have_delirium)],
    lasting_rules: &[LastingRule {
        text: "Creatures with power 2 or less can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_with_power_two_or_less,
    }],
    ..oracle::MOURNWILLOW
};
