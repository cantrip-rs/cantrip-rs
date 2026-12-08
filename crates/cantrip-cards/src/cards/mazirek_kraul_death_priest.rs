use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player sacrifices another permanent" (CR 701.21a, 603.10a): a permanent that a sacrifice moved from the battlefield
/// under any player's control, this creature's controller's or an opponent's, but not this creature itself. One trigger for each
/// permanent, and this creature sacrificed beside others still sees them (the ruling).
fn a_player_sacrifices_another_permanent(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match triggers::sacrificed(event) {
        Some(old) if old != me.source => Fired::PLAIN,
        _ => None,
    }
}

/// "Put a +1/+1 counter on each creature you control" (CR 122.1, 608.2): on the creatures its controller controls as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_player_sacrifices_another_permanent),
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever a player sacrifices another permanent, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::MAZIREK_KRAUL_DEATH_PRIEST
};
