use cantrip_api::*;
use cantrip_mechanics::{copy, history, library, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top fourteen cards of your library. Put all Doctor cards revealed this way into your graveyard and the rest on the bottom of
/// your library in a random order" (CR 701.20, 401.4). All of them go, so nobody is asked; a library with fewer cards reveals what it has.
fn reveal_fourteen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 14);
    if revealed.is_empty() {
        return Ok(());
    }
    let doctor = g.words(item.object).subtype(Subtype::Doctor);
    g.reveal(you, &revealed);
    let (doctors, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.into_iter().partition(|&card| g.chars(card).has_subtype(doctor));
    g.put_into_graveyard(&doctors);
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

/// "You may have The Fourteenth Doctor enter as a copy of a Doctor card in your graveyard that was put there from your library this turn. If
/// you do, it gains haste until end of turn" (CR 614.1c, 707.2): a choice, not a target (CR 608.2d), of any such card however it was put
/// there. The haste is no part of the copy effect's exceptions, so no copiable value, and it stays whatever copy effect is applied next.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let doctor = g.words(entry.object).subtype(Subtype::Doctor);
    let mut cards = history::put_into_graveyard_from_library_this_turn(g, entry.controller);
    cards.retain(|&card| g.chars(card).has_subtype(doctor));
    if copy::enter_as_copy_and(g, entry, &cards, |_, copy| copy, CopyAlso::NONE, &copy::COPY_AS_ENTERS)?.is_some() {
        entry.haste_this_turn = true;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        reveal_fourteen,
        "When you cast this spell, reveal the top fourteen cards of your library. Put all Doctor cards revealed this way into your graveyard and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::THE_FOURTEENTH_DOCTOR
};
