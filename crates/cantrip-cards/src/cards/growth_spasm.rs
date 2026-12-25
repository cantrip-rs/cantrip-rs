use cantrip_api::*;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Create a 0/1 colorless Eldrazi
/// Spawn creature token. It has "Sacrifice this token: Add {C}."" (CR 701.23, 111.1): the basic land enters tapped and the library
/// is shuffled, then the Spawn is made under the caster's control.
fn search_basic_land_tapped_then_create_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    g.end_sentence();
    tokens::create_an_eldrazi_spawn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_basic_land_tapped_then_create_spawn),
    ..oracle::GROWTH_SPASM
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
