use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a tapped 4/4 green Rhino Warrior creature token for each tapped creature you control." (CR 111.1, 608.2h): counted
/// once, before any token is made, and the tokens enter together.
fn crash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let tapped = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).count();
    tokens::create_tapped(g, you, &tokens::RHINO_WARRIOR, tapped as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], crash), ..oracle::CRASH_THE_PARTY };

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO_WARRIOR];
