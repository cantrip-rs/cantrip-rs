use cantrip_api::*;
use cantrip_mechanics::each_discards_cards;
use cantrip_oracle as oracle;

/// "Each player discards three cards" (CR 701.9, 101.4): every player chooses three cards of their hand, all of it if fewer, and the
/// cards are discarded together.
fn each_player_discards_three_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    each_discards_cards(g, &players, item.object, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_discards_three_cards),
    ..oracle::DELIRIUM_SKEINS
};
