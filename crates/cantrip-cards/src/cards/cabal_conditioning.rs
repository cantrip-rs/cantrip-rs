use cantrip_api::*;
use cantrip_mechanics::{each_discards_cards, targets};
use cantrip_oracle as oracle;

/// "Any number of target players each discard a number of cards equal to the greatest mana value among permanents you control"
/// (CR 115.1, 701.9, 101.4): the number is read as the spell resolves, from the permanents its controller has then (none gives 0),
/// and the chosen players that are still legal targets discard it in turn order (CR 608.2b). A player may be the spell's own controller.
fn each_discards_greatest_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players = targets::legal_players(g, item);
    let count = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id)).max().unwrap_or(0);
    each_discards_cards(g, &players, item.object, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)], each_discards_greatest_mana_value),
    ..oracle::CABAL_CONDITIONING
};
