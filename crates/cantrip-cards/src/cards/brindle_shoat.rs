use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 green Boar creature token Brindle Shoat makes when it dies.
pub static BOAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Boar)
};

/// "When this creature dies, create a 3/3 green Boar creature token" (CR 111.1, 111.4): under the controller it had as it died.
fn create_a_boar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BOAR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, create_a_boar, "When this creature dies, create a 3/3 green Boar creature token.")],
    ..oracle::BRINDLE_SHOAT
};

pub static EXTRA: &[&CardDef] = &[&BOAR];
