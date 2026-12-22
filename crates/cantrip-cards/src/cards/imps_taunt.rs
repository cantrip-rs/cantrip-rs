use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Target creature attacks this turn if able." (CR 508.1d, 611.2c): a requirement on the one creature the spell targeted,
/// read at every declaration of attackers this turn; it is no longer on it once it is another object (CR 400.7).
fn attacks_this_turn_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], attacks_this_turn_if_able),
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::IMPS_TAUNT
};
