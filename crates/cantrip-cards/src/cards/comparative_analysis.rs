use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

/// Target player draws two cards, if the player is still a legal target (CR 121.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ways: &[surge::way(mana("{2}{U}"), "Surge {2}{U}")],
    ..oracle::COMPARATIVE_ANALYSIS
};
