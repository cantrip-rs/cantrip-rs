use cantrip_api::*;
use cantrip_mechanics::{history, targets, targets::filters};
use cantrip_oracle as oracle;

/// "Rite of Consumption deals damage equal to the sacrificed creature's power to target player or planeswalker. You gain life
/// equal to the damage dealt this way." (CR 608.2h, 120.4b, 119.3): the power as the creature last existed on the battlefield, a
/// power of 0 or less dealing none (CR 120.8), and the life is the damage actually dealt.
fn consume(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = history::sacrificed_creatures_power(g, item.object);
    if power > 0 && g.target_legal(item, 0) {
        let dealt = g.damage(item.object, g.state().target(item, 0), power as u32);
        g.gain_life(item.controller, dealt as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], consume),
    // "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 601.2h)
    additional_cost: Some(Cost::sacrifice(1, filters::creature)),
    ..oracle::RITE_OF_CONSUMPTION
};
