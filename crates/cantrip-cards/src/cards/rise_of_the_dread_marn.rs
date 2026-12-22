use cantrip_api::*;
use cantrip_mechanics::{foretell, history, tokens};
use cantrip_oracle as oracle;

/// A 2/2 black Zombie Berserker creature token (CR 111.4, 205.3m). Rise of the Dread Marn creates X of these.
pub static ZOMBIE_BERSERKER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Zombie Berserker)
};

/// "Create X 2/2 black Zombie Berserker creature tokens, where X is the number of nontoken creatures that died this turn." (CR 111.1,
/// 700.4): anybody's creatures, counted as the spell resolves, so one that died in response counts too.
fn create_zombie_berserkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = history::creatures_died_this_turn_that(g, None, |left| !g.obj(left.id).token);
    tokens::create(g, item.controller, &ZOMBIE_BERSERKER, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_zombie_berserkers),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{B}")),
    ..oracle::RISE_OF_THE_DREAD_MARN
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_BERSERKER];
