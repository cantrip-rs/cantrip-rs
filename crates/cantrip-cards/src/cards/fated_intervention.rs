use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 3/3 green Centaur enchantment creature tokens. If it's your turn, scry 2." (CR 111.1, 608.2c, 701.22a): the
/// tokens are made for the spell's controller; the scry happens only if it is that player's turn as this resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CENTAUR_ENCHANTMENT, 2)?;
    effects::scry_two_if_its_your_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FATED_INTERVENTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::CENTAUR_ENCHANTMENT];
