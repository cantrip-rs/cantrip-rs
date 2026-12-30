use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 4/4 black Horror creature token Hunted Lammasu gives an opponent.
pub static HORROR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Horror)
};

/// "Target opponent creates a 4/4 black Horror creature token" (CR 111.2, 608.2b): under that opponent's control.
fn target_opponent_creates_a_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &HORROR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, target_opponent_creates_a_horror, "When this creature enters, target opponent creates a 4/4 black Horror creature token.")
        .targets(&[targets::OPPONENT])],
    ..oracle::HUNTED_LAMMASU
};

pub static EXTRA: &[&CardDef] = &[&HORROR];
