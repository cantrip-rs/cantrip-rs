use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. You create a token that's a copy of that creature." The copiable values are taken
/// before the creature leaves (CR 608.2h), so the token copies it as it last was on the battlefield. With the target gone, nothing happens.
fn return_target_creature_and_create_a_copy_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature);
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_target_creature_and_create_a_copy_of_it),
    ..oracle::SUPPLANT_FORM
};
