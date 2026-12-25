use cantrip_api::*;
use cantrip_mechanics::exchange;
use cantrip_oracle as oracle;

/// "Exchange your hand and graveyard. Exile Harness Infinity." (CR 701.12d, 701.12f): the cards of the two zones trade places, and the
/// spell then exiles itself as it resolves.
fn exchange_hand_and_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exchange::zones(g, item.controller, ZoneKind::Hand, ZoneKind::Graveyard);
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exchange_hand_and_graveyard), ..oracle::HARNESS_INFINITY };
