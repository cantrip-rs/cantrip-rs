use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "A Zombie card and a Swamp card" (CR 205.3, 701.23b): up to one of each, both words read through Corpse Harvester's text
/// (CR 612.2).
const ZOMBIE_AND_SWAMP: Selection =
    select::one_card_of_each_subtype::<{ sub(Subtype::Zombie) }, { sub(Subtype::Swamp) }>("Zombie and Swamp");

/// "Search your library for a Zombie card and a Swamp card, reveal them, put them into your hand, then shuffle" (CR 701.23). Either
/// may be left unfound (CR 701.23b; the ruling: "You do not have to find a Zombie card or swamp card if you do not want to").
fn search_for_a_zombie_and_a_swamp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, ZOMBIE_AND_SWAMP, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}, {T}").and(sacrifice(1, targets::filters::creature)),
        search_for_a_zombie_and_a_swamp,
        "{1}{B}, {T}, Sacrifice a creature: Search your library for a Zombie card and a Swamp card, reveal them, put them into your hand, then shuffle.",
    )],
    ..oracle::CORPSE_HARVESTER
};
