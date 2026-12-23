use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for an artifact card, put it onto the battlefield, then shuffle" (CR 701.23). The search may find nothing
/// (CR 701.23b); the artifacts sacrificed may include this creature (it is an artifact).
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::ARTIFACT_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}").and(sacrifice(3, targets::filters::artifact)), fetch, "{T}, Sacrifice three artifacts: Search your library for an artifact card, put it onto the battlefield, then shuffle.")],
    ..oracle::KULDOTHA_FORGEMASTER
};
