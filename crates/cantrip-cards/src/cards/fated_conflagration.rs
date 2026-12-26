use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Fated Conflagration deals 5 damage to target creature or planeswalker. If it's your turn, scry 2." (CR 120.3, 701.22a).
/// Whether it is the controller's turn is read as the spell resolves (CR 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<5>(g, item)?;
    effects::scry_two_if_its_your_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect),
    ..oracle::FATED_CONFLAGRATION
};
