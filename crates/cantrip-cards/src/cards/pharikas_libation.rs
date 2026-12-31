use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

/// Mode 2: "Target opponent sacrifices an enchantment of their choice." (CR 701.21a, 608.2b): an enchantment creature is one.
fn sacrifice_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 1, |chars| chars.is(CardType::Enchantment))?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(target_player_sacrifices_a_creature, "Target opponent sacrifices a creature of their choice.").targets(&[targets::OPPONENT]),
    mode(sacrifice_an_enchantment, "Target opponent sacrifices an enchantment of their choice.").targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PHARIKAS_LIBATION };
