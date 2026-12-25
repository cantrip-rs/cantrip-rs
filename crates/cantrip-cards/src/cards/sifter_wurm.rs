use cantrip_api::*;
use cantrip_mechanics::{effects::scry_then_reveal_top, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, scry 3, then reveal the top card of your library. You gain life equal to that card's mana value."
/// (CR 701.22, 701.20a, 202.3): the life gained is the mana value of the revealed card; a land has mana value 0, so gains nothing.
fn scry_three_then_gain_life_of_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = scry_then_reveal_top::<3>(g, item)? else { return Ok(()) };
    let life = g.mana_value(top) as i32;
    g.gain_life(item.controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, scry_three_then_gain_life_of_top, "When this creature enters, scry 3, then reveal the top card of your library. You gain life equal to that card's mana value. (To scry 3, look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)")],
    ..oracle::SIFTER_WURM
};
