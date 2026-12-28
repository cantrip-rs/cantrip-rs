use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+0 until end of turn and can't be blocked this turn." Overloaded (CR 702.96a), each creature
/// you control: the +1/+0 goes to those there as it resolves, but "can't be blocked" changes no characteristic, so it is a rule of
/// the game about whatever creatures you control as blockers are chosen (CR 611.2c, 509.1b, ruling of 2017-03-14).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 1, 0);
        }
        if item.way == WAY_OVERLOAD {
            g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
        } else {
            for creature in creatures {
                g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{3}{U}{R}")),
    lasting_rules: &[LastingRule {
        text: "Each creature you control can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::TELEPORTAL
};
