use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Roll a d8. Reveal cards from the top of your library until you reveal a creature card with mana value equal to the result. Put
/// that card onto the battlefield and the rest on the bottom of your library in a random order." (CR 706.2, 701.20a, 401.4): with no
/// such card the whole library is revealed and put back in a random order, which is not a shuffle.
fn roll_and_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let result = g.roll_die(you, 8).result;
    let (creature, rest) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature) && i64::from(q.mana_value(card)) == i64::from(result));
    if let Some(creature) = creature {
        g.put_onto_battlefield(creature, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}, {T}"),
        roll_and_reveal,
        "{4}{G}, {T}: Roll a d8. Reveal cards from the top of your library until you reveal a creature card with mana value equal to the result. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::BAG_OF_TRICKS
};
