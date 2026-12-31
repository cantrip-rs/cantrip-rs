use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Players can't search libraries this turn. Draw a card." (CR 101.2, 611.2c, 701.23): every player, the caster too, for what is on the
/// stack already and what comes later in the turn; then the caster draws. What else an effect says is still done: "then
/// shuffle" shuffles, and only a "you may search" is no choice to make, so it shuffles nothing (the 2005-10-01 rulings).
fn no_searches_this_turn_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lasting_rules::lasting_rule_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

/// The rule is about players and takes in no object (`LastingRuleKind::CantSearch`).
fn no_object(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    false
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], no_searches_this_turn_then_draw),
    lasting_rules: &[LastingRule {
        text: "Players can't search libraries this turn.",
        rule: LastingRuleKind::CantSearch,
        applies: no_object,
    }],
    ..oracle::SHADOW_OF_DOUBT
};
