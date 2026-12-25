use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Whenever one or more opponents each lose exactly 1 life" (CR 119.3, 603.2c): one loss of exactly 1 life by an opponent. The combat
/// damage of several creatures is one loss of all of it. Add `.once_per_batch()`: opponents who lose 1 each at the same time are one
/// trigger, whatever another opponent lost with them.
fn opponent_loses_exactly_one_life(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta: -1, .. } if *player != me.controller => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Put a +1/+1 counter on Ob Nixilis. Exile the top card of your library. Until your next end step, you may play that card." (CR
/// 122.1, 305.1): the card is exiled though Ob Nixilis has left and no counter can be put on it.
fn grow_and_exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    library::exile_top_play_until_your_next_end_step(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LIFE_CHANGE, opponent_loses_exactly_one_life),
        grow_and_exile_the_top_card,
        "Whenever one or more opponents each lose exactly 1 life, put a +1/+1 counter on Ob Nixilis. Exile the top card of your library. Until your next end step, you may play that card.",
    )
    .once_per_batch()],
    ..oracle::OB_NIXILIS_CAPTIVE_KINGPIN
};
