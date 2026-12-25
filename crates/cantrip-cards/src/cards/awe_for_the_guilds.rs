use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Monocolored creatures" (CR 105.2a, 611.2c): each creature exactly one color, asked as the rule is read, so a monocolored creature
/// that enters later can't block either. Colorless creatures and those of two or more colors are not monocolored (CR 105.2b, 105.2c).
fn monocolored_creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).colors.is_monocolored()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule { text: "Monocolored creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: monocolored_creatures }],
    ..oracle::AWE_FOR_THE_GUILDS
};
