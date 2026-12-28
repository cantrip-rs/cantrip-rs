use cantrip_api::*;
use cantrip_mechanics::{effects, each_discards_cards};
use cantrip_oracle as oracle;

/// "Each player draws two cards, then discards three cards, then loses 4 life" (CR 121.2c, 101.4, 701.9a, 119.3): everyone draws in
/// turn order, the draws are all done, then each chooses three cards and they are discarded together, then each player loses 4 life.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_draws::<2>(g, item)?;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    each_discards_cards(g, &players, item.object, 3)?;
    effects::each_player_loses_life::<4>(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::URZAS_GUILT };
