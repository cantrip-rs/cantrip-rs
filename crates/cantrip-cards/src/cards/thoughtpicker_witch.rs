use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, targets::filters, top_of_library};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice a creature: Look at the top two cards of target opponent's library, then exile one of them" (CR 118.3, 701.21,
/// 608.2b). The cost is paid as the ability is activated. A library of fewer than two shows what it has (CR 609.3), and the
/// controller of the ability chooses the one to exile from among those looked at; the other, if any, stays on top. With the
/// target no longer legal nothing happens.
fn look_at_top_two_exile_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let looked = top_of_library(g, opponent, 2);
    g.look_at(item.controller, &looked);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, looked, select::cards(select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, filters::creature)),
        look_at_top_two_exile_one,
        "{1}, Sacrifice a creature: Look at the top two cards of target opponent's library, then exile one of them.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::THOUGHTPICKER_WITCH
};
