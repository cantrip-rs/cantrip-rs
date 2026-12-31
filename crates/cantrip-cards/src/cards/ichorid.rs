use cantrip_api::*;
use cantrip_mechanics::select::{self, part, up_to};
use cantrip_mechanics::{choose, effects, graveyards, triggers};
use cantrip_oracle as oracle;

/// "A black creature card other than this card": the color word read through this card's words (CR 612.2).
fn other_black(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let black = q.words(choice.source).color(Color::Black);
    Verdict::each(choice, |card| card != choice.source && q.chars(card).colors.has(black))
}

/// "You may exile a black creature card other than this card from your graveyard. If you do, return this card to the
/// battlefield." (CR 608.2d, 118.12, 400.7): the card is chosen as the ability resolves.
fn exile_another_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let rule = Selection::new(up_to(1)).with(select::CREATURE).with(part(&(other_black as SelectFn), 0, "other than this card, black")).called("black creature");
    if let Some(&card) = choose::select(g, you, item.object, Purpose::Exile, cards, rule)?.first() {
        g.exile(card);
        g.end_sentence();
        effects::return_this_card_to_battlefield(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature."),
        triggered(
            triggers::YOUR_UPKEEP,
            exile_another_to_return,
            "At the beginning of your upkeep, if this card is in your graveyard, you may exile a black creature card other than this card from your graveyard. If you do, return this card to the battlefield.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        // It works only from the graveyard (CR 113.6b, 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::ICHORID
};
