use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 2/2 blue Bird enchantment creature tokens with flying. Scry 1." (CR 701.22): the tokens first, then the scry.
fn create_two_birds_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BIRD_ENCHANTMENT, 2)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_birds_then_scry),
    ..oracle::RISE_OF_EAGLES
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD_ENCHANTMENT];
