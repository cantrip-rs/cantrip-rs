use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card
/// onto the battlefield, then shuffle" (CR 701.23, 202.3).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_one_more_than_the_sacrificed_to_battlefield(g, item, select::CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G/P}, {T}").and(sacrifice(1, targets::filters::creature)), search, "{1}{G/P}, {T}, Sacrifice a creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.")
        .sorcery_speed()],
    ..oracle::BIRTHING_POD
};
