use cantrip_api::*;
use cantrip_mechanics::effects::pump_creatures_you_control;
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control with power 4 or greater. Then creatures you control get +X/+X until end of turn,
/// where X is the number of cards in your hand." (CR 121.1, 608.2c, 611.2c): X is counted after the draw, once, and the creatures
/// are those controlled as that sentence is followed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let big = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.power.unwrap_or(0) >= 4
        })
        .count() as u32;
    g.draw(you, big);
    g.end_sentence();
    let x = g.state().zone(Zone::hand(you)).len() as i32;
    pump_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BECOME_THE_AVALANCHE };
