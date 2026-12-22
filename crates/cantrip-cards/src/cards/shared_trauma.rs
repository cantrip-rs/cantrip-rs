use cantrip_api::*;
use cantrip_mechanics::join_forces;
use cantrip_oracle as oracle;

/// "Each player mills X cards, where X is the total amount of mana paid this way": all of them together (CR 701.17a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = join_forces::total_mana_paid(g, item)?;
    let mills: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, paid)).collect();
    g.mill_together(&mills);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SHARED_TRAUMA };
