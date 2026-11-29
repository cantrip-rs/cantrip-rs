use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_onto_battlefield;
use cantrip_mechanics::{effects, haste_until_end_of_turn, select};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for a creature card with mana value X or less?",
    "Then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "Search your library and/or graveyard for a creature card with mana value X or less and put it onto the battlefield. If
/// you search your library this way, shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until end
/// of turn." (CR 701.23, 701.24, 611.2c)
///
/// `search_zone_and_or_library_onto_battlefield` with the graveyard: the library is searched only if you choose to, a card
/// that fits may be left unfound there (CR 701.23b), and it is shuffled whether or not one is found; a graveyard-only search
/// shuffles nothing. An {X} in a library or graveyard
/// is 0 (CR 202.3e, the ruling), as `mana_value` reads it. The bonus is for the creatures you control as it resolves (CR
/// 611.2c), the one just put onto the battlefield among them, and is given whether or not a card was found (the rulings);
/// its enters triggers wait until the spell has finished resolving (CR 603.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let rule = Selection::new(select::up_to(1)).with(select::CREATURE).with(select::mana_value_at_most(x)).called("creature");
    search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you)], &ASK, rule)?;
    if x >= 10 {
        instruction(g, |g| {
            for id in effects::pump_creatures_you_control(g, item, x as i32, x as i32) {
                haste_until_end_of_turn(g, item.object, id);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FINALE_OF_DEVASTATION };
