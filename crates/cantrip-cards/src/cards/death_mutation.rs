use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. It can't be regenerated. Create X 1/1 green Saproling creature tokens, where X is that
/// creature's mana value" (CR 701.19c, 111.1): the mana value is read before the creature is destroyed, as it last existed
/// (CR 608.2h). A creature of mana value 0 makes no tokens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(creature);
    destroy_target_no_regen(g, item, 0);
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effect),
    ..oracle::DEATH_MUTATION
};
