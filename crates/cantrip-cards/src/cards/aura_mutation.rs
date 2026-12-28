use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target enchantment. Create X 1/1 green Saproling creature tokens, where X is that enchantment's mana value."
/// (CR 701.8a, 111.1): the mana value is read before the enchantment is destroyed, so it is its own as it last existed
/// (CR 608.2h), and the Saprolings come even if it is indestructible. A target no longer legal gives nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchantment) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(enchantment);
    destroy_target(g, item, 0);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ENCHANTMENT], effect), ..oracle::AURA_MUTATION };
