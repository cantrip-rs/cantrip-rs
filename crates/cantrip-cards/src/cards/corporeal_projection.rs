use cantrip_api::*;
use cantrip_mechanics::{myriad, overload, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains myriad until end of turn." Overloaded (CR 702.96a), each creature you control does (CR
/// 611.2c). The granted ability is the card's delayed ability 1, myriad's attack trigger; its exile at end of combat is the
/// card's delayed ability 0 (`myriad::EXILE`), as it is for a creature with myriad printed on it (CR 702.116a).
fn grant_myriad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    let this = g.obj(item.object).card;
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 1)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], grant_myriad),
    overload: Some(mana("{3}{U}{U}{R}{R}")),
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    ..oracle::CORPOREAL_PROJECTION
};
