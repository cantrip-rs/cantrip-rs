use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 black Kavu creature token Penumbra Kavu makes when it dies.
pub static BLACK_KAVU: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Kavu)
};

/// "When this creature dies, create a 3/3 black Kavu creature token" (CR 111.1, 111.4): under the controller it had as it died.
fn create_a_black_kavu(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BLACK_KAVU, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, create_a_black_kavu, "When this creature dies, create a 3/3 black Kavu creature token.")],
    ..oracle::PENUMBRA_KAVU
};

pub static EXTRA: &[&CardDef] = &[&BLACK_KAVU];
