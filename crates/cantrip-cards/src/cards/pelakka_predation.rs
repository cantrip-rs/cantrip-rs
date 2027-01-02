use cantrip_api::*;
use cantrip_mechanics::{hand::discard_chosen_from_revealed_hand, mana, targets};
use cantrip_oracle as oracle;

/// Target opponent reveals their hand; you choose a card from it with mana value 3 or greater (CR 202.3; an {X} in a hand is 0, CR
/// 202.3e); they discard it. Asked even when nothing in the hand is eligible: looking at the hand is part of the spell.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    discard_chosen_from_revealed_hand(g, item, player, Purpose::TakeFromHand, |q, c| q.mana_value(c) >= 3)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::PELAKKA_CAVERNS
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    back: Some(&BACK),
    ..oracle::PELAKKA_PREDATION
};
