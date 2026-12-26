use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature you control. If it's your turn, scry 2." (CR 707.2, 111.1, 608.2c, 701.22a):
/// the copy is made for the spell's controller; the scry happens only if it is that player's turn as this resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copy_of_target(g, item)?;
    effects::scry_two_if_its_your_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    ..oracle::FATED_INFATUATION
};
