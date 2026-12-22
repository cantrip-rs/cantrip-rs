use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card
/// onto the battlefield, then shuffle" (CR 701.23, 202.3): the sacrificed creature is read as it last was on the battlefield
/// (CR 608.2h), so a token that copies nothing counts as 0 and a copy as what it copied. The search may find nothing (CR 701.23b);
/// the library is shuffled either way.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let wanted = g.mana_value(sacrificed) + 1;
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_exactly(wanted));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G/P}, {T}").and(sacrifice(1, targets::filters::creature)), search, "{1}{G/P}, {T}, Sacrifice a creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.")
        .sorcery_speed()],
    ..oracle::BIRTHING_POD
};
