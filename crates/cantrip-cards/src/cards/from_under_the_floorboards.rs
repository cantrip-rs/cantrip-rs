use cantrip_api::*;
use cantrip_mechanics::{madness, tokens};
use cantrip_oracle as oracle;

/// "Create three tapped 2/2 black Zombie creature tokens and you gain 3 life. If this spell's madness cost was paid, instead create X
/// of those tokens and you gain X life." (CR 614.1a, 702.35a): the number is three, or the X announced for the madness cost; the tokens
/// enter tapped either way.
fn zombies_and_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if madness::paid(g, item.object) { g.obj(item.object).x } else { 3 };
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, n)?;
    g.gain_life(item.controller, n as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], zombies_and_life),
    madness: Some(mana("{X}{B}{B}")),
    ..oracle::FROM_UNDER_THE_FLOORBOARDS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
