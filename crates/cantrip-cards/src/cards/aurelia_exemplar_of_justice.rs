use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, that creature gets +2/+0, gains trample if it's red, and gains vigilance if it's white." (CR 608.2c, 611.2a,
/// 613.1f): the colors are read as the ability resolves, through the words of this card's text (CR 612.2), and what was given stays
/// whatever the creature's colors become. Nothing if no target was chosen or it is illegal by then (CR 608.2b).
fn empower(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let colors = g.chars(creature).colors;
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 0);
        if colors.has(words.color(Color::Red)) {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        }
        if colors.has(words.color(Color::White)) {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            empower,
            "At the beginning of combat on your turn, choose up to one target creature you control. Until end of turn, that creature gets +2/+0, gains trample if it's red, and gains vigilance if it's white.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, 1)]),
    ],
    ..oracle::AURELIA_EXEMPLAR_OF_JUSTICE
};
