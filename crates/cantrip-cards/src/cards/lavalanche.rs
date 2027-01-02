use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Lavalanche deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller
/// controls." (CR 120.3, 107.3m, 608.2b): X is the X it was cast with, and all the damage is one event. No creature is targeted.
fn deal_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    effects::damage_target_and_each_creature_its_player_controls(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], deal_x), ..oracle::LAVALANCHE };
