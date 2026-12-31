use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Add {B}{B}{B}{B}. Target opponent gains control of this creature" (CR 605.1a, 611.2a): it has a target, so it is no mana ability
/// and uses the stack, and with the target illegal it does nothing, the mana included (CR 608.2b).
fn add_four_black_then_target_opponent_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::B, 4);
    g.end_sentence();
    effects::target_player_gains_control_of_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        add_four_black_then_target_opponent_gains_control_of_this,
        "{T}: Add {B}{B}{B}{B}. Target opponent gains control of this creature. (Activate only as an instant.)",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::WITCH_ENGINE
};
