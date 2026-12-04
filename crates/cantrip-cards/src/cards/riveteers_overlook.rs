use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::select::{basic_land_of_types, up_to, Selection};
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "A basic Swamp, Mountain, or Forest card", which may be left unfound (CR 701.23b); the types are read through the words of
/// the land's text (CR 612.2).
const BASIC_CARD: Selection =
    Selection::of(up_to(1), &[basic_land_of_types::<{ sub(Subtype::Swamp) }, { sub(Subtype::Mountain) }, { sub(Subtype::Forest) }>()])
        .called("basic Swamp, Mountain, or Forest");

/// "When you do, search your library for a basic Swamp, Mountain, or Forest card, put it onto the battlefield tapped, then
/// shuffle and you gain 1 life." (CR 603.12, 701.23, 701.24): the reflexive ability exists only if the land was sacrificed; the
/// life is gained after the shuffle, whether or not a card was found.
fn search_then_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, BASIC_CARD, true)?;
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::sacrifice_this_when_you_do,
        "When this land enters, sacrifice it. When you do, search your library for a basic Swamp, Mountain, or Forest card, put it onto the battlefield tapped, then shuffle and you gain 1 life.",
    )],
    delayed: &[delayed_trigger(
        search_then_gain_1,
        "When you do, search your library for a basic Swamp, Mountain, or Forest card, put it onto the battlefield tapped, then shuffle and you gain 1 life.",
    )],
    ..oracle::RIVETEERS_OVERLOOK
};
