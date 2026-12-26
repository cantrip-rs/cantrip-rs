use cantrip_api::*;
use cantrip_mechanics::{counters, effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your draw step, draw an additional card and remove two hour counters from this enchantment."
/// (CR 603.2, 121.1, 122.1): the extra card, then the two counters come off this enchantment (fewer if it has fewer).
fn draw_an_additional_card_and_remove_two_hours(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.remove_counters(item.object, CounterKind::Hour, 2);
    Ok(())
}

/// "Your maximum hand size is equal to the number of hour counters on this enchantment." (CR 402.2): the maximum applies to its
/// controller alone, and it is asked again whenever the rule is judged, so it follows the counters as they change.
fn controller_only(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.is_on_battlefield(asker.source) && player == asker.controller
}

/// The hour counters on this enchantment, read as the maximum hand size (CR 402.2).
fn hour_counters_on_this(q: &dyn Query, asker: &Asker) -> Option<u32> {
    Some(counters::on_this::<{ CounterKind::Hour as usize }>(q, asker))
}

/// "Whenever you discard a card, you lose 1 life." (CR 701.9a, 603.2): each card discarded is its own event.
fn lose_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Hour as usize }, 7>),
    abilities: &[
        triggered(
            triggers::YOUR_DRAW_STEP,
            draw_an_additional_card_and_remove_two_hours,
            "At the beginning of your draw step, draw an additional card and remove two hour counters from this enchantment.",
        ),
        triggered(triggers::YOU_DISCARD, lose_one_life, "Whenever you discard a card, you lose 1 life."),
    ],
    play_rules: &[PlayRule::MaximumHandSizeOf(controller_only, hour_counters_on_this)],
    ..oracle::MIDNIGHT_OIL
};
