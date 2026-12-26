use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets, tokens, top_of_library};
use cantrip_oracle as oracle;

const COUNTERS: [CounterKind; 4] = [CounterKind::Flying, CounterKind::FirstStrike, CounterKind::Lifelink, CounterKind::Vigilance];

/// "Put a +1/+1 counter and a counter from among flying, first strike, lifelink, or vigilance on it." (CR 122.1b, 608.2d): the kind is
/// chosen as the ability resolves, and the two counters are put on at once.
fn put_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let picked = choose::one_of(g, item.controller, item.object, COUNTERS.iter().copied().map(Label::Counter).collect())?;
    g.add_counters_together(&[(creature, CounterKind::PlusOne, 1), (creature, COUNTERS[picked as usize], 1)]);
    Ok(())
}

/// "−3: Look at the top seven cards of your library. You may put a permanent card with mana value 3 or less from among them onto the
/// battlefield with a shield counter on it. Put the rest on the bottom of your library in a random order." (CR 122.1c, 401.4, 614.1c).
fn permanent_with_a_shield_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 7);
    g.look_at(you, &looked);
    let rule = Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).with(select::mana_value_at_most(3)).called("permanent card");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
    if let Some(&card) = chosen.first() {
        g.put_all_onto_battlefield_with_counters(&[(card, you, false)], &[(CounterKind::Shield, 1)])?;
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

fn create_five_angels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ANGEL_3_3_FLYING, 5)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            put_two_counters,
            "+1: Choose up to one target creature. Put a +1/+1 counter and a counter from among flying, first strike, lifelink, or vigilance on it.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-3),
            permanent_with_a_shield_counter,
            "\u{2212}3: Look at the top seven cards of your library. You may put a permanent card with mana value 3 or less from among them onto the battlefield with a shield counter on it. Put the rest on the bottom of your library in a random order.",
        ),
        ability(loyalty(-7), create_five_angels, "\u{2212}7: Create five 3/3 white Angel creature tokens with flying."),
    ],
    ..oracle::ELSPETH_RESPLENDENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL_3_3_FLYING];
