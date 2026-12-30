use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "A spell or ability causes its controller to shuffle their library" (CR 701.24): the player shuffling is the controller of the
/// spell or ability whose effect does it. A shuffle no spell or ability makes, as a mulligan's, is none.
fn its_controller_shuffles(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Shuffled { player, .. } if q.effect_controller() == Some(*player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

fn that_player_puts_a_card_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let hand = g.hand_of(player).to_vec();
    let on_top = choose::select(g, player, item.object, Purpose::PutOnTop, hand, select::CARD)?;
    g.put_into_library(&on_top, LibraryPlace::Top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SHUFFLED, its_controller_shuffles),
        that_player_puts_a_card_on_top,
        "Whenever a spell or ability causes its controller to shuffle their library, that player puts a card from their hand on top of their library.",
    )],
    ..oracle::WIDESPREAD_PANIC
};
