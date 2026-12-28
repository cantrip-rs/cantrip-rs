use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "Return it to the battlefield face down under your control" (CR 708.3, 603.10a, 400.7): the card it became in the graveyard, if it is
/// still there (the ruling), as a plain face-down 2/2 that its morph cost can turn up. Every card of a merged one comes back (CR 731.3c).
fn return_it_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.found_all_after_move(item.object).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard)).collect();
    g.put_all_onto_battlefield_face_down(&cards, item.controller, FaceDown::Bare, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{R}{R}")), "Morph {4}{R}{R}")],
    abilities: &[
        triggered(triggers::THIS_DIES, return_it_face_down, "When this creature dies, return it to the battlefield face down under your control."),
        triggered(triggers::THIS_TURNED_FACE_UP, effects::damage_each_player_n::<2>, "When this creature is turned face up, it deals 2 damage to each player."),
    ],
    ..oracle::ASHCLOUD_PHOENIX
};
