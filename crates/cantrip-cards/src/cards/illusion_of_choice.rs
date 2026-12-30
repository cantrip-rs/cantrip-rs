use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "You choose how each player votes this turn. Draw a card." (CR 611.2a, 608.2c): every vote cast later in the turn is the
/// caster's to choose, by whatever spell or ability it is held (`cantrip_mechanics::vote`); then the caster draws.
fn choose_votes_this_turn_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lasting_rules::lasting_rule_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

/// The rule is about players and takes in no object (`LastingRuleKind::YouChooseEachVote`).
fn no_object(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    false
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], choose_votes_this_turn_then_draw),
    lasting_rules: &[LastingRule {
        text: "You choose how each player votes this turn.",
        rule: LastingRuleKind::YouChooseEachVote,
        applies: no_object,
    }],
    ..oracle::ILLUSION_OF_CHOICE
};
