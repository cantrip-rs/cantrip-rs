use cantrip_api::*;
use cantrip_mechanics::{devoid, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land an opponent controls enters" (CR 603.6a), about the player who controls it as it enters: "that player".
fn a_land_an_opponent_controls_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let land = triggers::opponents_land_entering(q, me, event)?;
    Fired::about(Target::Player(q.controller(land)))
}

/// "That player exiles the top two cards of their library and you draw two cards" (CR 701.13a, 121.1): you draw two however many were
/// exiled (the ruling).
fn exile_two_and_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        let top = top_of_library(g, player, 2);
        g.exile_all(&top);
    }
    g.draw(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_an_opponent_controls_enters),
        exile_two_and_draw_two,
        "Whenever a land an opponent controls enters, that player exiles the top two cards of their library and you draw two cards.",
    )],
    ..oracle::SIRE_OF_STAGNATION
};
