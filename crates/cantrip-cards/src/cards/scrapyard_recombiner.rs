use cantrip_api::*;
use cantrip_mechanics::{library, modular, select, targets};
use cantrip_oracle as oracle;

const CONSTRUCT_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Construct)]).called("Construct");

/// "Search your library for a Construct card, reveal it, put it into your hand, then shuffle" (CR 701.23, 701.20).
fn search_for_a_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, CONSTRUCT_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[
        modular::TRIGGER,
        ability(
            TAP.and(sacrifice(1, targets::filters::artifact)),
            search_for_a_construct,
            "{T}, Sacrifice an artifact: Search your library for a Construct card, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::SCRAPYARD_RECOMBINER
};
