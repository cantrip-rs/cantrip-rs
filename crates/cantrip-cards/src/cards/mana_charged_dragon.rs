use cantrip_api::*;
use cantrip_mechanics::{join_forces, pump, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +X/+0 until end of turn, where X is the total amount of mana paid this way."
fn pump_by_mana_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = join_forces::total_mana_paid(g, item)?;
    pump(g, item.object, item.object, paid as i32, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        pump_by_mana_paid,
        "Join forces — Whenever this creature attacks or blocks, each player starting with you may pay any amount of mana. This creature gets +X/+0 until end of turn, where X is the total amount of mana paid this way.",
    )],
    ..oracle::MANA_CHARGED_DRAGON
};
