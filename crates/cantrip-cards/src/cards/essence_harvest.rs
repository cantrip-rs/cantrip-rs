use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Target player loses X life and you gain X life, where X is the greatest power among creatures you control." (CR 119.3,
/// 107.1b, 608.2h): X is read as this resolves, 0 with no creature or a negative greatest power (the ruling).
fn harvest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, item.controller).max(0);
    effects::target_player_loses_life_you_gain_life(g, item, x)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], harvest), ..oracle::ESSENCE_HARVEST };
