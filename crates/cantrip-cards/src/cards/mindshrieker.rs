use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "{2}: Target player mills a card. This creature gets +X/+X until end of turn, where X is the milled card's mana value."
/// (CR 701.17a, 611.2a): the card is read where it went, the graveyard or where a replacement effect put it, and X is the mana values of the milled cards together when a replacement effect made the mill bigger
/// (CR 701.17d).
fn mill_a_card_and_pump_by_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let milled = g.mill_result(player, 1).milled;
    g.end_sentence();
    let x = milled.iter().map(|&card| g.mana_value(card) as i32).sum();
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        mill_a_card_and_pump_by_its_mana_value,
        "{2}: Target player mills a card. This creature gets +X/+X until end of turn, where X is the milled card's mana value.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MINDSHRIEKER
};
