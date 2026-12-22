use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::library::find_to_battlefield;
use cantrip_mechanics::select::{basic_land_of_types, up_to, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A basic Forest, Plains, or Island card", which may be left unfound (CR 701.23b); the types are read through the words of the
/// land's text (CR 612.2).
const BASIC_CARD: Selection =
    Selection::of(up_to(1), &[basic_land_of_types::<{ sub(Subtype::Forest) }, { sub(Subtype::Plains) }, { sub(Subtype::Island) }>()])
        .called("basic Forest, Plains, or Island");

/// "When you do, search your library for a basic Forest, Plains, or Island card, put it onto the battlefield tapped, then shuffle and
/// you gain 1 life." (CR 603.12, 701.23, 701.24): the reflexive ability exists only if the land was sacrificed; the life is gained
/// after the shuffle, whether or not a card was found.
fn search_then_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, BASIC_CARD, true)?;
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::sacrifice_this_when_you_do,
        "When this land enters, sacrifice it. When you do, search your library for a basic Forest, Plains, or Island card, put it onto the battlefield tapped, then shuffle and you gain 1 life.",
    )],
    delayed: &[delayed_trigger(
        search_then_gain_1,
        "When you do, search your library for a basic Forest, Plains, or Island card, put it onto the battlefield tapped, then shuffle and you gain 1 life.",
    )],
    ..oracle::BROKERS_HIDEOUT
};
