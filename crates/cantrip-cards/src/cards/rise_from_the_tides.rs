use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a tapped 2/2 black Zombie creature token for each instant and sorcery card in your graveyard." (CR 111.1, 608.2h):
/// counted as it resolves, this spell still on the stack (the ruling).
fn zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = effects::instant_and_sorcery_cards_in_graveyard(g, item.controller) as u32;
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], zombies), ..oracle::RISE_FROM_THE_TIDES };

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
