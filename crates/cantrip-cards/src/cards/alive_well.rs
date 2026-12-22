use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, tokens};
use cantrip_oracle as oracle;

/// The 3/3 green Centaur creature token Alive makes.
pub static CENTAUR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Centaur)
};

/// "Create a 3/3 green Centaur creature token." (CR 111.1, 701.7a).
fn alive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CENTAUR, 1)?;
    Ok(())
}

pub static ALIVE: CardDef = CardDef { spell: spell(&[], alive), ..oracle::ALIVE };

/// "You gain 2 life for each creature you control." The creatures are counted as Well resolves (CR 608.2h, the ruling), so a
/// fused Alive's Centaur counts, and the life is gained at once (CR 119.3).
fn well(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as i32;
    g.gain_life(item.controller, 2 * creatures);
    Ok(())
}

pub static WELL: CardDef = CardDef { spell: spell(&[], well), ..oracle::WELL };

pub static CARD: CardDef = CardDef { split: Some((&ALIVE, &WELL)), fuse: true, ..oracle::ALIVE_WELL };

pub static EXTRA: &[&CardDef] = &[&ALIVE, &WELL, &CENTAUR];
