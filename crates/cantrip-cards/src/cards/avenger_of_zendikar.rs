use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PutCounters", "put a +1/+1 counter on each Plant creature you control?", "", "Put counters", "Don't");

/// "Create a 0/1 green Plant creature token for each land you control" (CR 111.1, 608.2h): the lands its controller controls as the
/// ability resolves, not as it triggered, all the Plants created together; none with no land.
fn plant_for_each_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::PLANT, lands)?;
    Ok(())
}

/// "You may put a +1/+1 counter on each Plant creature you control" (CR 603.5, 122.1): asked as the ability resolves, and if so every
/// creature with the subtype Plant its controller then controls gets one, all at once - any Plant, not only this creature's tokens,
/// the word read through this card's text (CR 612.2).
fn counter_on_each_plant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::counters_on_each_creature_of_subtype_you_control(g, item, Subtype::Plant, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            plant_for_each_land,
            "When this creature enters, create a 0/1 green Plant creature token for each land you control.",
        ),
        triggered(
            triggers::LANDFALL,
            counter_on_each_plant,
            "Landfall \u{2014} Whenever a land you control enters, you may put a +1/+1 counter on each Plant creature you control.",
        ),
    ],
    ..oracle::AVENGER_OF_ZENDIKAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT];
