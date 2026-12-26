use cantrip_api::*;
use cantrip_mechanics::{damage_target, library, targets};
use cantrip_oracle as oracle;

/// "Whenever one or more loyalty counters are removed from Chandra" (CR 603.2c, 122.1): each removal at once is one trigger with its
/// number, whether damage (CR 120.3c), a cost (CR 606.4) or an effect took them.
fn loyalty_removed(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersRemoved { object, kind: CounterKind::Loyalty, amount, .. } if object == me.source && amount > 0 => {
            Some(Fired { subject: Target::None, data: [amount as u32, 0] })
        }
        _ => None,
    }
}

/// "She deals that much damage to target opponent or planeswalker."
fn deal_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.data[0]);
    Ok(())
}

fn exile_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_this_turn(g, item.controller, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::COUNTERS, loyalty_removed),
            deal_that_much,
            "Whenever one or more loyalty counters are removed from Chandra, she deals that much damage to target opponent or planeswalker.",
        )
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
        ability(loyalty(1), library::exile_top_card_play_this_turn, "+1: Exile the top card of your library. You may play it this turn."),
        ability(loyalty(-7), exile_seven, "\u{2212}7: Exile the top seven cards of your library. You may play them this turn."),
    ],
    ..oracle::CHANDRA_FIRE_ARTISAN
};
