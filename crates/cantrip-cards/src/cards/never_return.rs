use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker." (CR 701.8a).
pub static NEVER: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::destroy_first_target),
    ..oracle::NEVER
};

/// "Exile target card from a graveyard. Create a 2/2 black Zombie creature token." (CR 701.13a, 111.1). The Zombie
/// is made whether or not the card could be exiled; with the target illegal the spell does not resolve (CR 608.2b).
fn return_(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static RETURN: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], return_),
    ..oracle::RETURN
};

pub static CARD: CardDef = CardDef {
    split: Some((&NEVER, &RETURN)),
    ..oracle::NEVER_RETURN
};

pub static EXTRA: &[&CardDef] = &[&NEVER, &RETURN];
