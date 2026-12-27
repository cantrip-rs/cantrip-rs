use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The 2/2 blue Bird enchantment creature token with flying (CR 111.4, 205.2a): `tokens::BLUE_BIRD`, an enchantment as well.
pub static BLUE_ENCHANTMENT_BIRD: CardDef = CardDef { types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]), ..tokens::BLUE_BIRD };

/// "Create two 2/2 blue Bird enchantment creature tokens with flying. Scry 1." (CR 701.22): the tokens first, then the scry.
fn create_two_birds_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BLUE_ENCHANTMENT_BIRD, 2)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_birds_then_scry),
    ..oracle::RISE_OF_EAGLES
};

pub static EXTRA: &[&CardDef] = &[&BLUE_ENCHANTMENT_BIRD];
