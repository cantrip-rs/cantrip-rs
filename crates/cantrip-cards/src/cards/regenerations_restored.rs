use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vanishing};
use cantrip_oracle as oracle;

/// "Scry 1 and you gain 1 life" (CR 701.22a, 119.3), once for each removal event however many time counters came off together
/// (`triggers::TIME_COUNTERS_REMOVED_FROM_THIS`). "Then if this enchantment has no time counters on it, exile it" (CR 608.2c) is
/// checked as it stands now: it is exiled only with no time counters left and while it is still on the battlefield (CR 400.7). "When you
/// do" (CR 603.12) is a reflexive trigger, put on the stack only if it went to exile. Vanishing's own sacrifice (CR 702.63a) is another
/// trigger of the same event: if that one resolves first, there is nothing left to exile.
fn scry_gain_and_exile_it_when_no_time_counters_are_left(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    effects::gain_life_amount::<1>(g, item)?;
    if g.obj(item.object).counters(CounterKind::Time) == 0 && g.is_on_battlefield(item.object) {
        let exiled = g.exile(item.object);
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            let this = g.card_id(&CARD);
            g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<12>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            triggers::TIME_COUNTERS_REMOVED_FROM_THIS,
            scry_gain_and_exile_it_when_no_time_counters_are_left,
            "Whenever one or more time counters are removed from this enchantment, scry 1 and you gain 1 life. Then if this enchantment has no time counters on it, exile it. When you do, take an extra turn after this one.",
        ),
    ],
    delayed: &[delayed_trigger(effects::take_an_extra_turn, "When you do, take an extra turn after this one.")],
    ..oracle::REGENERATIONS_RESTORED
};
