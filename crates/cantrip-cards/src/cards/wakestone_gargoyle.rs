use cantrip_api::*;
use cantrip_mechanics::lasting_rules::lasting_rule_this_turn;
use cantrip_oracle as oracle;

/// "Creatures you control with defender" (CR 611.2c, 109.5): asked as attackers are declared, so one that came under your control or
/// gained defender after the ability resolved can attack too (the ruling), and one that left it can't.
fn your_creatures_with_defender(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    let chars = q.chars(id);
    q.controller(id) == asker.controller && chars.is(CardType::Creature) && chars.has(Keyword::Defender)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        lasting_rule_this_turn,
        "{1}{W}: Creatures you control with defender can attack this turn as though they didn't have defender.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures you control with defender can attack this turn as though they didn't have defender.",
        rule: LastingRuleKind::CanAttackDespiteDefender,
        applies: your_creatures_with_defender,
    }],
    ..oracle::WAKESTONE_GARGOYLE
};
