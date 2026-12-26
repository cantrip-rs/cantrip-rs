use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

const ALL_COLORS: ColorSet = ColorSet(
    ColorSet::of(Color::White).0 | ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0,
);

/// The Kavu token of the first ability: white, blue, black, red and green (CR 105.2, 111.3).
static KAVU: CardDef = CardDef {
    colors: Some(ALL_COLORS),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Kavu)
};

fn create_a_kavu(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KAVU, 1)?;
    Ok(())
}

/// The number of colors an object is (CR 105.2): 0 for a colorless one.
fn number_of_colors(q: &dyn Query, id: ObjectId) -> i32 {
    q.chars(id).colors.iter().count() as i32
}

/// "For each of them, put a number of +1/+1 counters on it equal to the number of colors it is" (CR 608.2h): the counters of both
/// targets are put on them together, each counted for itself.
fn counters_for_each_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters: Vec<(ObjectId, CounterKind, i32)> = targets::legal_objects(g, item)
        .into_iter()
        .map(|creature| (creature, CounterKind::PlusOne, number_of_colors(g, creature)))
        .filter(|&(_, _, n)| n > 0)
        .collect();
    g.add_counters_together(&counters);
    Ok(())
}

/// "Target multicolored card from your graveyard" (CR 105.2b): a card of two or more colors.
fn multicolored_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[]) && matches!(t, Target::Object(id) if number_of_colors(q, id) >= 2)
}

/// "Return target multicolored card from your graveyard to your hand. If that card was all colors, draw a card and create two Treasure
/// tokens": the card's colors are the ones it had in the graveyard (CR 608.2h).
fn return_a_multicolored_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let was_all_colors = number_of_colors(g, card) == 5;
    g.return_to_hand(&[card]);
    g.end_sentence();
    if was_all_colors {
        g.draw(item.controller, 1);
        tokens::create(g, item.controller, &tokens::TREASURE, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), create_a_kavu, "+1: Create a 3/3 Kavu creature token with trample that's all colors."),
        ability(
            loyalty(-3),
            counters_for_each_color,
            "\u{2212}3: Choose up to two target creatures. For each of them, put a number of +1/+1 counters on it equal to the number of colors it is.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-6),
            return_a_multicolored_card,
            "\u{2212}6: Return target multicolored card from your graveyard to your hand. If that card was all colors, draw a card and create two Treasure tokens.",
        )
        .targets(&[target(multicolored_card_in_your_graveyard)]),
    ],
    ..oracle::JARED_CARTHALION
};

pub static EXTRA: &[&CardDef] = &[&KAVU, &tokens::TREASURE];
