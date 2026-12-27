use cantrip_api::*;
use cantrip_mechanics::{combat, overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you don't control gets -2/-0 until end of turn and attacks this turn if able." Overloaded (CR 702.96a), each
/// creature you don't control the spell affects gets it (CR 611.2c). The attack requirement is the card's lasting rule on each
/// creature (CR 508.1d, 611.2c); a creature that is no longer a legal target is not affected (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_dont_control(g, item);
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, -2, 0);
            g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{3}{U}{R}")),
    lasting_rules: &[combat::MUST_ATTACK_THIS_TURN],
    ..oracle::CHEMISTERS_TRICK
};
