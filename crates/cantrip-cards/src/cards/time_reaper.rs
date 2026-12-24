use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// "Target face-up card they own in exile" (CR 115.1, 406.3): "they" are the player dealt the damage, the trigger's subject. A
/// card exiled face down, as a foretold one is, can't be the target (the ruling).
fn face_up_exiled_card_that_player_owns(q: &dyn Query, _: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(id), Target::Player(p)) => q.obj(id).zone == Zone::exile(p) && !q.obj(id).face_down,
        _ => false,
    }
}

/// The card goes on the bottom of its owner's library, and "if you do" (CR 118.12) the life is gained: with its one target
/// illegal nothing of this happens (CR 608.2b).
fn put_it_on_the_bottom_then_gain_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_into_library(&[card], LibraryPlace::Bottom);
    effects::gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        put_it_on_the_bottom_then_gain_3,
        "Consume Anomaly \u{2014} Whenever this creature deals combat damage to a player, put target face-up card they own in exile on the bottom of their library. If you do, you gain 3 life.",
    )
    .targets(&[target(face_up_exiled_card_that_player_owns)])],
    ..oracle::TIME_REAPER
};
