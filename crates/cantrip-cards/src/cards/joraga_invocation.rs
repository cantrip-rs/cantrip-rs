use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Each creature you control gets +3/+3 until end of turn and must be blocked this turn if able." Only the creatures you control
/// as it resolves get +3/+3 (CR 611.2c); the requirement reaches the ones that arrive later.
fn pump_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_you_control(g, item, 3, 3);
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], pump_and_must_be_blocked),
    lasting_rules: &[LastingRule {
        text: "Each creature you control must be blocked this turn if able.",
        rule: LastingRuleKind::MustBeBlocked,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::JORAGA_INVOCATION
};
