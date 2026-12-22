use cantrip_api::*;
use cantrip_mechanics::{library, vote};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle. Will of the
/// Planeswalkers."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_two_basic_lands_onto_the_battlefield_tapped(g, item)?;
    vote::planeswalk_or_chaos(g, item, &CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["planeswalk", "chaos"], ..oracle::PATH_OF_THE_ANIMIST };
