use cantrip_api::*;
use cantrip_mechanics::{effects, reinforce, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): each mode has its own target (CR 115.1). Reinforce 1—{W} (CR 702.77a) is a separate ability from hand.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::exile_first_target, "Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    abilities: &[reinforce::ability::<1>(mana("{W}"), "Reinforce 1—{W} ({W}, Discard this card: Put a +1/+1 counter on target creature.)")],
    ..oracle::BREAK_TIES
};
