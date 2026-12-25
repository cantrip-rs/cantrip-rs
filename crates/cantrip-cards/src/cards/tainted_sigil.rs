use cantrip_api::*;
use cantrip_oracle as oracle;

/// You gain life equal to the total life lost by all players this turn (CR 119.3).
fn gain_life_lost_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let total: u32 = g.state().seats().map(|p| g.history().life_lost(p)).sum();
    g.gain_life(item.controller, total as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), gain_life_lost_this_turn,
        "{T}, Sacrifice this artifact: You gain life equal to the total life lost by all players this turn.")],
    ..oracle::TAINTED_SIGIL
};
