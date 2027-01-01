use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "AssignAsThoughUnblocked",
    "have your creatures assign their combat damage this turn as though they weren't blocked?",
    "Every creature you control, blocked or not, deals its combat damage to what it attacks",
    "As though unblocked",
    "Don't",
);

/// "You may have creatures you control assign their combat damage this turn as though they weren't blocked." (CR 608.2d, 609.4,
/// 510.1c): chosen once, as the spell resolves; then a rule about whatever creatures you control when damage is assigned (CR
/// 611.2c), one that arrived later among them.
fn may_assign_as_though_unblocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], may_assign_as_though_unblocked),
    lasting_rules: &[LastingRule {
        text: "Creatures you control assign their combat damage this turn as though they weren't blocked.",
        rule: LastingRuleKind::AssignsDamageAsThoughUnblocked,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::PREDATORY_FOCUS
};
