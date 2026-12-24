use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each creature with mana value X" (CR 202.3): asked as the rule is read, of the X fixed as the ability resolved
/// (`Query::replacement_value`), so a creature that enters later in the turn is taken in too (CR 611.2c, the 2006-02-01 ruling).
fn creature_with_mana_value_x(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.mana_value(id) == q.replacement_value()
}

/// "Can't attack or block" is one instruction (CR 608.2c) that starts both rules. A creature already attacking or blocking
/// stays in the combat (CR 506.4a).
fn creatures_with_mana_value_x_cant_attack_or_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for rule in [0, 1] {
            g.add_lasting_rule_with_value(item, rule, Target::None, item.x, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        creatures_with_mana_value_x_cant_attack_or_block,
        "{X}, {T}: Each creature with mana value X can't attack or block this turn.",
    )],
    lasting_rules: &[
        LastingRule {
            text: "Each creature with mana value X can't attack this turn.",
            rule: LastingRuleKind::CantAttack,
            applies: creature_with_mana_value_x,
        },
        LastingRule {
            text: "Each creature with mana value X can't block this turn.",
            rule: LastingRuleKind::CantBlock,
            applies: creature_with_mana_value_x,
        },
    ],
    ..oracle::DRONING_BUREAUCRATS
};
