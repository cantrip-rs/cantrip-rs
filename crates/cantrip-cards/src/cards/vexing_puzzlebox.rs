use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Put a number of charge counters on this artifact equal to the result." (CR 706.2, 122.1): of dice rolled together, every die
/// not ignored, the result being "only what wasn't ignored" (the ruling of 2022-06-10), added up (`sums_per_subject`),
/// one below 0 as it is and only the total no lower than 0 (CR 107.1b).
fn charge_with_the_result(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::Charge, (item.data[0] as i32).max(0));
    }
    Ok(())
}

/// "Add one mana of any color. Roll a d20." (CR 605.1a, 605.3b): a mana ability, so the die is rolled at once, as the mana is made.
fn add_one_and_roll(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(color) = color {
        g.add_mana(asker.controller, color.mana(), 1);
    }
    g.roll_die(asker.controller, 20);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die_with_its_result),
            charge_with_the_result,
            "Whenever you roll one or more dice, put a number of charge counters on this artifact equal to the result.",
        )
        .sums_per_subject(),
        mana_ability(TAP, add_any_color(1).by(add_one_and_roll), "{T}: Add one mana of any color. Roll a d20."),
        ability(
            TAP.and(remove_counters(CounterKind::Charge, 100)),
            library::search_for_an_artifact_onto_the_battlefield,
            "{T}, Remove 100 charge counters from this artifact: Search your library for an artifact card, put that card onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::VEXING_PUZZLEBOX
};
