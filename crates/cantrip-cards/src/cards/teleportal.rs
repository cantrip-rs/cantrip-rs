use cantrip_api::*;
use cantrip_mechanics::{overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+0 until end of turn and can't be blocked this turn." Overloaded (CR 702.96a), each
/// creature you control does (CR 611.2c): the creatures are those on the battlefield as it resolves. Both for the rest of the
/// turn (CR 611.2a, 509.1b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 1, 0);
            g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{3}{U}{R}")),
    ..oracle::TELEPORTAL
};
