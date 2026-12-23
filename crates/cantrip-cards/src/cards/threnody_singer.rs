use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, pump, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature an opponent controls gets -X/-0 until end of turn, where X is your devotion to blue."
/// X is counted as the ability resolves (CR 608.2h), this creature included while it is on the battlefield (CR 700.5), blue read
/// through the words of this card's text (CR 612). A target that has gone gets nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let blue = g.words(item.object).color(Color::Blue);
    let x = devotion(g, item.controller, blue) as i32;
    pump(g, item.object, creature, -x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effect,
            "When this creature enters, target creature an opponent controls gets -X/-0 until end of turn, where X is your devotion to blue.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::THRENODY_SINGER
};
