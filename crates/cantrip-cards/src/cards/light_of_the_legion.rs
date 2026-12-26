use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each white creature you control" (CR 608.2h, 122.1): the creatures that are white, and yours, as the
/// ability resolves, all at once; the color word is read through the source's text (CR 612.2).
fn counter_on_each_white_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    let mut creatures = g.permanents_of(item.controller);
    creatures.retain(|&id| {
        let chars = g.chars(id);
        chars.is(CardType::Creature) && chars.colors.has(white)
    });
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            triggers::THIS_DIES,
            counter_on_each_white_creature_you_control,
            "When this creature dies, put a +1/+1 counter on each white creature you control.",
        ),
    ],
    ..oracle::LIGHT_OF_THE_LEGION
};
