use cantrip_api::*;
use cantrip_mechanics::join_forces;
use cantrip_oracle as oracle;

/// "Each player draws X cards, where X is the total amount of mana paid this way": in turn order from the active player
/// (CR 121.2c), not optional.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = join_forces::total_mana_paid(g, item)?;
    for player in g.state().apnap().collect::<Vec<_>>() {
        g.draw(player, paid);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MINDS_AGLOW };
