use cantrip_api::*;
use cantrip_mechanics::{choose, library, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top four cards of your library in a face-down pile, then exile the top four cards of your library in a face-up pile. An
/// opponent chooses one of those piles. Put that pile into your graveyard. Look at the cards in the other pile. You may cast a spell from
/// among them without paying its mana cost. Put the rest into your hand." (CR 406.3, 700.3, 608.2c-d, 608.2g): the library makes the
/// piles, so with fewer than eight cards the second is smaller or empty (the ruling). Nobody sees the face-down pile until you
/// look at it as the pile you keep, or it reaches the graveyard. One spell may be cast, its timing ignored (CR 608.2g).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 4);
    let face_down = g.exile_face_down(&top, None);
    let top = top_of_library(g, you, 4);
    let face_up = g.exile_all(&top);
    if face_down.is_empty() {
        return Ok(());
    }
    let verb = "chooses which of the two piles goes into your graveyard; you keep the other";
    let Some(opponent) = choose::an_opponent(g, you, item.object, verb, 0)? else { return Ok(()) };
    let (graveyard, kept) = choose::face_down_or_face_up_pile(g, opponent, item.object, face_down, face_up)?;
    g.put_into_graveyard(&graveyard);
    let kept = library::still_exiled(g, &kept);
    g.look_at(you, &kept);
    choose::cast_up_to_free(g, you, item.object, &kept, 1)?;
    let rest = library::still_exiled(g, &kept);
    g.return_to_hand(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ABSTRACT_PERFORMANCE };
