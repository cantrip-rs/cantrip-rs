use cantrip_api::*;
use cantrip_mechanics::{pump, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. If that card is a land card, this creature gets -4/-0 until end of turn. Otherwise,
/// this creature gets +2/+0 until end of turn." (CR 701.13a, 608.2c, 611.2a): "otherwise" is whenever no land card was exiled, so
/// an empty library gives +2/+0 too, as it does for explore (CR 701.44a).
fn exile_top_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    let land = top.first().is_some_and(|&card| g.chars(card).is(CardType::Land));
    g.exile_all(&top);
    g.end_sentence();
    pump(g, item.object, item.object, if land { -4 } else { 2 }, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}"), exile_top_and_pump, "{R}: Exile the top card of your library. If that card is a land card, this creature gets -4/-0 until end of turn. Otherwise, this creature gets +2/+0 until end of turn.")],
    ..oracle::CHAOS_HARLEQUIN
};
