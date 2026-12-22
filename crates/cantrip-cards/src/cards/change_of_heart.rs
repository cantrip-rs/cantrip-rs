use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target creature can't attack this turn." (CR 508.1c, 611.2c): a restriction on the one creature the spell targeted, for
/// this turn; it is no longer on that object once it is another object (CR 400.7).
fn cant_attack_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], cant_attack_this_turn),
    lasting_rules: &[LastingRule {
        text: "Target creature can't attack this turn.",
        rule: LastingRuleKind::CantAttack,
        applies: lasting_rules::the_object_named,
    }],
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::CHANGE_OF_HEART
};
