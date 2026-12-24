use cantrip_api::*;
use cantrip_mechanics::{demonstrate, targets};
use cantrip_oracle as oracle;

/// "Return target card from your graveyard to your hand. You gain life equal to that card's mana value. Exile Healing Technique"
/// (CR 400.3, 202.3, 119.3). The mana value is the card's as it was in the graveyard, read before it moves (CR 608.2h). With its
/// only target illegal the spell does nothing and is put into the graveyard instead of exiled (CR 608.2b). "Your" on an
/// opponent's copy is that opponent; exiling a copy, it ceases to exist (CR 707.10a).
fn return_gain_life_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let value = g.mana_value(card);
    g.return_to_hand(&[card]);
    g.gain_life(item.controller, value as i32);
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD], return_gain_life_exile_this),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)")],
    ..oracle::HEALING_TECHNIQUE
};
