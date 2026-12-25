use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another permanent you control enters, if it wasn't put onto the battlefield with this ability" (CR 603.4, 603.6a):
/// not one this ability is putting there as it resolves (`Query::instructing`), an ability of this very Kodama - what another
/// Kodama's puts there counts. How a permanent entered never changes, so the condition is not asked again as this resolves.
fn another_permanent_enters_not_put_by_this_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let entered = triggers::another_permanent_you_control_enters_with_mana_value_at_least(q, me, event, 0)?;
    let this_ability = me.instance().map(|instance| instance.ability);
    if q.instructing().is_some_and(|item| item.object == me.source && Some(item.ability) == this_ability) {
        return None;
    }
    Fired::about(Target::Object(entered))
}

/// "You may put a permanent card with equal or lesser mana value from your hand onto the battlefield" (CR 110.4a, 202.3): against
/// the mana value of the permanent that entered, now or as it last was on the battlefield (CR 608.2h). An {X} is 0 on both
/// sides (ruling 2020-11-10).
fn may_put_a_permanent_card_no_greater(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(entered) = item.subject.object() else { return Ok(()) };
    let limit = g.mana_value(entered);
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, card| {
        targets::is_permanent_card(&g.chars(card)) && g.mana_value(card) <= limit
    })?;
    Ok(())
}

/// Reach is a core keyword (CR 702.17). Partner is characteristics only, as for Rograkh, Son of Rohgahh (CR 702.124a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_permanent_enters_not_put_by_this_ability),
        may_put_a_permanent_card_no_greater,
        "Whenever another permanent you control enters, if it wasn't put onto the battlefield with this ability, you may put a permanent card with equal or lesser mana value from your hand onto the battlefield.",
    )],
    ..oracle::KODAMA_OF_THE_EAST_TREE
};
