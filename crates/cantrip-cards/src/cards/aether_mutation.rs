use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Create X 1/1 green Saproling creature tokens, where X is that creature's mana value."
/// (CR 400.3, 111.1): the mana value is read before the creature leaves, so it is its own as it last existed on the battlefield
/// (CR 608.2h).
fn return_it_then_create_saprolings_for_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(creature);
    g.return_to_hand(&[creature]);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_it_then_create_saprolings_for_its_mana_value),
    ..oracle::AETHER_MUTATION
};
