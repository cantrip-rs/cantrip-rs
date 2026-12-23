use cantrip_api::*;
use cantrip_mechanics::{populate, targets};
use cantrip_oracle as oracle;

/// "{2}{G}: Exile target creature card from a graveyard, then populate" (CR 701.36a): the exile and the populate are one ability on
/// one resolution. A target gone by then makes the ability do nothing (CR 608.2b), as Abyssal Harvester's exile does.
fn exile_it_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile_all(&[card]);
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}"),
        exile_it_then_populate,
        "{2}{G}: Exile target creature card from a graveyard, then populate. (Create a token that's a copy of a creature token you control.)",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::SELESNYA_EULOGIST
};
