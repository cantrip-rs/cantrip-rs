use cantrip_api::*;
use cantrip_mechanics::library::rest_to_bottom_in_random_order;
use cantrip_mechanics::{permanents_with_subtype_you_control, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top six cards of your library. Put all Goblin creature cards with mana value 5 or less from among them onto the
/// battlefield and the rest on the bottom of your library in a random order." (CR 701.20a, 202.3, 401.4): the qualifying cards
/// enter together under your control, an {X} in a cost counting as 0; a library with fewer cards shows what it has (CR
/// 609.3). The rest, a Goblin that could not enter among them, go to the bottom at random.
fn reveal_six_put_small_goblins_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 6);
    g.reveal(you, &revealed);
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let small: Vec<(ObjectId, PlayerId)> = revealed
        .iter()
        .copied()
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Creature) && chars.has_subtype(goblin) && g.mana_value(card) <= 5
        })
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&small)?;
    rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

/// "It gets +1/+1 until end of turn for each other Goblin you control" (CR 608.2h, 611.2c): counted as this resolves, every other
/// Goblin permanent of yours, creature or not, and the bonus is fixed then (the ruling).
fn grows_for_each_other_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let you = item.controller;
    let itself = g.permanents_of(you).into_iter().any(|id| id == item.object && g.chars(id).has_subtype(goblin)) as usize;
    let others = (permanents_with_subtype_you_control(g, you, goblin) - itself) as i32;
    cantrip_mechanics::pump(g, item.object, item.object, others, others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            reveal_six_put_small_goblins_onto_battlefield,
            "When Muxus enters, reveal the top six cards of your library. Put all Goblin creature cards with mana value 5 or less from among them onto the battlefield and the rest on the bottom of your library in a random order.",
        ),
        triggered(triggers::THIS_ATTACKS, grows_for_each_other_goblin, "Whenever Muxus attacks, it gets +1/+1 until end of turn for each other Goblin you control."),
    ],
    ..oracle::MUXUS_GOBLIN_GRANDEE
};
