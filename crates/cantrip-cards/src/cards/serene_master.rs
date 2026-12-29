use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Exchange its power and the power of target creature it's blocking until end of combat" (CR 701.12a, 613.4b): the power each has as the
/// ability resolves is set for the other, by one effect. With this creature gone or phased out (CR 702.26b), or
/// either no longer a creature, there is no power to give and no part of the exchange happens.
fn exchange_powers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let Some(attacker) = targets::object(g, item, 0) else { return Ok(()) };
    if !g.is_on_battlefield(this) {
        return Ok(());
    }
    if let (Some(its), Some(attackers)) = (g.chars(this).power, g.chars(attacker).power) {
        instruction(g, |g| {
            g.add_effect(this, this, EffectKind::SetPower(attackers), Duration::EndOfCombat);
            g.add_effect(this, attacker, EffectKind::SetPower(its), Duration::EndOfCombat);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        exchange_powers,
        "Whenever this creature blocks, exchange its power and the power of target creature it's blocking until end of combat.",
    )
    .targets(&[targets::CREATURE_IT_IS_BLOCKING])],
    ..oracle::SERENE_MASTER
};
