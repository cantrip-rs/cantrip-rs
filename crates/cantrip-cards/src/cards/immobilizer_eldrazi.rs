use cantrip_api::*;
use cantrip_mechanics::{devoid, lasting_rules};
use cantrip_oracle as oracle;

/// "Each creature with toughness greater than its power" (CR 509.1b, 611.2c): of any controller, compared as blockers are declared and not
/// as the ability resolves (the 2016-01-22 ruling), so a creature that enters or changes later in the turn is judged as it is then.
fn creatures_with_toughness_greater_than_power(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.toughness > chars.power
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{2}{C}"),
        lasting_rules::lasting_rule_this_turn,
        "{2}{C}: Each creature with toughness greater than its power can't block this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Each creature with toughness greater than its power can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_with_toughness_greater_than_power,
    }],
    ..oracle::IMMOBILIZER_ELDRAZI
};
