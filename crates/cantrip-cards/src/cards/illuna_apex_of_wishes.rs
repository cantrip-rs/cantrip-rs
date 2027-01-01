use cantrip_api::*;
use cantrip_mechanics::{choose, library, mutate, targets};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland permanent card. Put that card onto the battlefield or into your
/// hand" (CR 701.13a, 608.2d): the choice is made with the card exiled, and nothing is asked when the library held none, nor of a
/// card that can't enter, which goes to the hand. The other
/// cards stay in exile. The options are named by Illuna's own card, as the merged creature may be another one's on top.
fn exile_until_a_nonland_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (_, found) = library::exile_until(g, you, None, &|q, card| targets::is_nonland_permanent_card(&q.chars(card)));
    let Some(found) = found else { return Ok(()) };
    let illuna = g.card_id(&CARD);
    if g.could_enter(found, you) && choose::one_of(g, you, item.object, vec![Label::Card(illuna, 0), Label::Card(illuna, 1)])? == 0 {
        g.put_onto_battlefield(found, you, false)?;
    } else {
        g.return_to_hand(&[found]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{R/G}{U}{U}"), "Mutate {3}{R/G}{U}{U}")],
    labels: &["Put it onto the battlefield", "Put it into your hand"],
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        exile_until_a_nonland_permanent_card,
        "Whenever this creature mutates, exile cards from the top of your library until you exile a nonland permanent card. Put that card onto the battlefield or into your hand.",
    )],
    ..oracle::ILLUNA_APEX_OF_WISHES
};
