use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token." The only target is checked as the spell
/// resolves; if it is illegal the whole spell does nothing (CR 608.2b), so no Zombie is created either.
fn exile_it_and_create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], exile_it_and_create_a_zombie),
    ..oracle::VILE_REBIRTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
