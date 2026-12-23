use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put that card
/// onto the battlefield, then shuffle" (CR 701.23, 202.3).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_one_more_than_the_sacrificed_to_battlefield(g, item, select::ARTIFACT_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}").and(sacrifice(1, targets::filters::another_artifact)), search, "{2}, {T}, Sacrifice another artifact: Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.")
        .sorcery_speed()],
    ..oracle::REPURPOSING_BAY
};
