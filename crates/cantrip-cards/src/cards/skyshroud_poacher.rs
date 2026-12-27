use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const ELF_PERMANENT_CARD: Selection =
    Selection::of(select::up_to(1), &[select::PERMANENT_CARD, select::subtype_card(Subtype::Elf)]).called("Elf permanent");

/// "Search your library for an Elf permanent card, put it onto the battlefield, then shuffle" (CR 701.23, 110.4a): a kindred
/// artifact or enchantment will do, an instant that is an Elf will not. Not a "may". "Elf" is read through this card's words
/// (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, ELF_PERMANENT_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        search,
        "{3}, {T}: Search your library for an Elf permanent card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::SKYSHROUD_POACHER
};
