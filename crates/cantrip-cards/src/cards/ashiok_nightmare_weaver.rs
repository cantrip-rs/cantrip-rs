use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top three cards of target opponent's library." (CR 406.2, 607.2a): exiled with Ashiok.
fn exile_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = top_of_library(g, opponent, 3);
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "That creature is a Nightmare in addition to its other types." (CR 205.1b, 611.2a): for as long as it is on the battlefield.
static ALSO_A_NIGHTMARE: EntersAs = EntersAs { subtypes: &[Subtype::Nightmare], ..EntersAs::NONE };

/// "Put a creature card with mana value X exiled with Ashiok onto the battlefield under your control." (CR 607.2a, 608.2d): chosen as
/// the ability resolves, among the cards exiled with this Ashiok by either ability (the rulings). With none of mana value X
/// nothing happens.
fn a_nightmare_wakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let rule = select::creature_cards(select::as_many_as_can(1)).with(select::mana_value_exactly(item.x));
    if !cantrip_api::select::first_answer(&*g, &rule, item.controller, item.object, &exiled, true).is_some_and(|cards| !cards.is_empty()) {
        return Ok(());
    }
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, exiled, rule)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.iter().map(|&card| (card, item.controller)).collect();
    g.put_all_onto_battlefield_becoming(&entering, item, &ALSO_A_NIGHTMARE, &[])?;
    Ok(())
}

/// "Exile all cards from all opponents' hands and graveyards." (CR 406.2, 607.2a): together, and exiled with Ashiok too.
fn exile_hands_and_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut cards: Vec<ObjectId> = Vec::new();
    for opponent in opponents {
        cards.extend(g.state().zone(Zone::hand(opponent)).iter().copied());
        cards.extend(g.state().graveyard_cards(opponent));
    }
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), exile_top_three, "+2: Exile the top three cards of target opponent's library.").targets(&[targets::OPPONENT]),
        ability(
            loyalty_minus_x(),
            a_nightmare_wakes,
            "\u{2212}X: Put a creature card with mana value X exiled with Ashiok onto the battlefield under your control. That creature is a Nightmare in addition to its other types.",
        ),
        ability(loyalty(-10), exile_hands_and_graveyards, "\u{2212}10: Exile all cards from all opponents' hands and graveyards."),
    ],
    ..oracle::ASHIOK_NIGHTMARE_WEAVER
};
