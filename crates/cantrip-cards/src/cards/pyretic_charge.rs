use cantrip_api::*;
use cantrip_mechanics::{effects, plot::plot};
use cantrip_oracle as oracle;

/// "Discard your hand, then draw four cards. For each card discarded this way, creatures you control get +1/+0 until end of
/// turn." The creatures are the ones you control as this resolves; the four cards
/// drawn count for nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = g.discard_hand(item.controller).len() as i32;
    g.draw(item.controller, 4);
    effects::pump_creatures_you_control(g, item, discarded, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[plot(mana("{3}{R}"), "Plot {3}{R} (You may pay {3}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)")],
    ..oracle::PYRETIC_CHARGE
};
