use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, targets, triggers};
use cantrip_oracle as oracle;

const DEVOTION: &str = "As long as your devotion to white and black is less than seven, Athreos isn't a creature.";

/// "Whenever a creature with a coin counter on it dies or is put into exile" (CR 700.4, 603.6c, 603.10a): a permanent that was
/// a creature with a coin counter as it last was on the battlefield, leaving it for a graveyard or for exile; about it.
fn creature_with_a_coin_counter_dies_or_is_exiled(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile))
                && q.obj(*old).counters(CounterKind::Coin) > 0
                && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Return that card to the battlefield under your control" (CR 400.7e, 110.2a): every card it became, where it still is. A
/// token left none.
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[])
}

// Indestructible is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::White as u8 | 1 << Color::Black as u8 }, 7>(DEVOTION)],
    abilities: &[
        triggered(triggers::YOUR_END_STEP, effects::put_counters_on_target::<{ CounterKind::Coin as usize }, 1>, "At the beginning of your end step, put a coin counter on another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_with_a_coin_counter_dies_or_is_exiled),
            return_that_card,
            "Whenever a creature with a coin counter on it dies or is put into exile, return that card to the battlefield under your control.",
        ),
    ],
    ..oracle::ATHREOS_SHROUD_VEILED
};
