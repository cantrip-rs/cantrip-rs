use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

const PUT_IT_ONTO_THE_BATTLEFIELD: Question = Question::new(
    "PutSearchedCreatureOntoBattlefield",
    "put the card you found onto the battlefield under your control?",
    "Only a creature card that doesn't have the chosen name goes there; any other card stays in the library",
    "Put it onto the battlefield",
    "Leave it in the library",
);

/// "Search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have
/// that name, you may put it onto the battlefield under your control. Then that player shuffles" (CR 701.23, 201.4). The card is not
/// revealed, so you are asked whatever it is: asking only about one that may be put there would tell the others what it is (CR 400.2).
fn search_then_that_player_names_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that) = item.subject else { return Ok(()) };
    let you = item.controller;
    let found = library::search(g, you, that, item.object, SearchDestination::Found, select::CARD)?;
    let ask = RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY };
    let Answer::Name(name) = g.ask(that, ask)? else { return Ok(()) };
    if let Some(&card) = found.first() {
        let may_enter = g.chars(card).is(CardType::Creature) && !name.is_some_and(|name| library::object_has_name(g, card, name));
        if effects::ask_may(g, you, item.object, Purpose::Ask(&PUT_IT_ONTO_THE_BATTLEFIELD))? && may_enter {
            g.put_onto_battlefield(card, you, false)?;
        }
    }
    g.shuffle(that);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        search_then_that_player_names_a_card,
        "Whenever this creature deals combat damage to a player, search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. Then that player shuffles.",
    )],
    ..oracle::SPHINX_AMBASSADOR
};
