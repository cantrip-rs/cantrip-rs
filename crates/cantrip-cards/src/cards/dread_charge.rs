use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Black creatures you control" (CR 105.2, 611.2c), asked as the rule is read: it changes no characteristics, so its set stays
/// open, and one that comes later or turns black is taken in.
fn black_creatures_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Creature) && c.colors.has(q.words(asker.source).color(Color::Black)) && q.controller(id) == asker.controller
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule {
        text: "Black creatures you control can't be blocked this turn except by black creatures.",
        rule: LastingRuleKind::CantBeBlockedExceptByColors(ColorSet::of(Color::Black)),
        applies: black_creatures_you_control,
    }],
    ..oracle::DREAD_CHARGE
};
