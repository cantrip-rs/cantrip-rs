use cantrip_api::*;
use cantrip_mechanics::{choose, effects, megamorph, triggers};
use cantrip_oracle as oracle;

/// "You may return this card from your graveyard to the battlefield face up or face down" (CR 113.6m, 608.2d, 708.3): whether, and which
/// way up, is chosen as the ability resolves (the ruling). Face down it is a plain 2/2 its megamorph cost can turn up.
/// Neither is offered where it can't enter that way (CR 608.2d): only face down where it would enter as a copy of a land under Worms of the Earth.
fn may_return_it_either_way_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bare = g.card_id(&intrinsic::MORPHED);
    let face_up = g.could_enter(item.object, item.controller);
    let face_down = g.could_enter_face_down(item.object, item.controller, bare);
    if !(face_up || face_down) || !effects::ask_may_this_card(g, item, Purpose::Ask(&RETURN))? {
        return Ok(());
    }
    match choose::option(g, item.controller, item.object, item.ability.card, u8::from(!face_up)..1 + u8::from(face_down))? {
        0 => drop(g.put_onto_battlefield(item.object, item.controller, false)?),
        _ => drop(g.put_onto_battlefield_face_down(item.object, item.controller, FaceDown::Bare, false)?),
    }
    Ok(())
}

const RETURN: Question = Question::new("ReturnToBattlefield", "return it from your graveyard to the battlefield?", "Face up or face down is asked next", "Return it", "Leave it");

pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{4}{G}")), "Megamorph {4}{G}")],
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
        may_return_it_either_way_up,
        "Whenever a permanent you control is turned face up, you may return this card from your graveyard to the battlefield face up or face down.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    labels: &["face up", "face down"],
    ..oracle::DEATHMIST_RAPTOR
};
