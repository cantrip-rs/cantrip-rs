use cantrip_api::*;
use cantrip_mechanics::{effects::pump_all_creatures, sacrifice_chosen};
use cantrip_oracle as oracle;

/// "Sacrifice a creature. When you do, ..." (CR 608.2c, 603.12): chosen as the spell resolves; the reflexive ability, about the
/// creature sacrificed, triggers only if one was.
fn sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature))?;
    if let Some(&creature) = sacrificed.permanents().first() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(creature));
    }
    Ok(())
}

/// "All creatures get -X/-X until end of turn, where X is the sacrificed creature's toughness", as it last existed on the
/// battlefield (CR 608.2h), and 0 if that was negative (CR 107.1b).
fn all_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let x = g.chars(creature).toughness.unwrap_or(0).max(0);
    pump_all_creatures(g, item.object, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], sacrifice),
    delayed: &[delayed_trigger(all_shrink, "All creatures get -X/-X until end of turn, where X is the sacrificed creature's toughness.")],
    ..oracle::TIP_THE_SCALES
};
