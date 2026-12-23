use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, pump, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is your devotion to black."
/// X is counted as the ability resolves (CR 608.2h), this creature included while it is on the battlefield (CR 700.5), black read
/// through the words of this card's text (CR 612). A target that has gone gets nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let black = g.words(item.object).color(Color::Black);
    let x = devotion(g, item.controller, black) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effect,
            "When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is your devotion to black.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::BLIGHT_BREATH_CATOBLEPAS
};
