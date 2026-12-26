use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, library, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

const COUNTERS: [CounterKind; 3] = [CounterKind::Reach, CounterKind::Vigilance, CounterKind::Trample];

/// "Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance counter, or a trample counter on it."
/// (CR 122.1b, 608.2d): the kind is chosen once the token is there, for each token if an effect made it more.
fn create_a_beast_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let beasts = tokens::create(g, item.controller, &tokens::BEAST_3_3, 1)?;
    for beast in beasts {
        let picked = choose::one_of(g, item.controller, item.object, COUNTERS.iter().copied().map(Label::Counter).collect())?;
        g.add_counters(beast, COUNTERS[picked as usize], 1);
    }
    Ok(())
}

fn mana_value_below(q: &dyn Query, choice: &Choice, bound: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) < bound)
}

/// "Search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle" (CR 701.23, 202.3):
/// lesser than the creature spell's, {X} as it was chosen for it and as 0 in the library.
fn find_a_lesser_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let lesser = select::part(&(mana_value_below as SelectFn), g.mana_value(spell), "with lesser mana value");
    library::find_to_battlefield(g, item.controller, item.object, select::CREATURE_CARD.with(lesser), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(targets::filters::creature, None)],
    abilities: &[
        ability(
            loyalty(1),
            create_a_beast_with_a_counter,
            "+1: Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance counter, or a trample counter on it.",
        ),
        ability(
            loyalty(-2),
            delayed::watch_for_the_next::<0>,
            "\u{2212}2: When you next cast a creature spell this turn, search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle.",
        ),
    ],
    delayed: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        find_a_lesser_creature,
        "When you next cast a creature spell this turn, search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::VIVIEN_MONSTERS_ADVOCATE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
