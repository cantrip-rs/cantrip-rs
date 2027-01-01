use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, tempting_offer};
use cantrip_oracle as oracle;

/// "Each opponent may return a creature card from their graveyard to the battlefield."
const OFFER: Question = Question::new("PutOntoBattlefield", "return a creature card from your graveyard to the battlefield?", "Choose one creature card in your graveyard", "Return one", "Don't return");

/// The creature card `player` chooses in their graveyard, not a target; none when there is none.
fn choose_creature_card(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Option<ObjectId>, Suspend> {
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let rule = select::creature_cards(select::as_many_as_can(1));
    Ok(choose::select(g, player, source, Purpose::PutOntoBattlefield, graveyard, rule)?.first().copied())
}

/// "Return a creature card from your graveyard to the battlefield", for the controller.
fn you_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = choose_creature_card(g, item.controller, item.object)? {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// "Return a creature card from your graveyard to the battlefield. Each opponent may return a creature card from their graveyard
/// to the battlefield. For each opponent who does, return a creature card from your graveyard to the battlefield." An opponent
/// with no creature card there that can enter can't accept (CR 608.2d), so is not asked. Once every opponent has decided, those who accepted choose in
/// turn and their cards return together (ruling 2013-10-17); the controller then returns one card for each of them, one after
/// another.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    you_return_a_creature(g, item)?;
    let accepted = tempting_offer::accepting_opponents(g, item.controller, |g, opponent| {
        let creatures: Vec<ObjectId> = g.state().graveyard_cards(opponent).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
        let has_one = creatures.into_iter().any(|card| g.could_enter(card, opponent));
        Ok(has_one && effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER))?)
    })?;
    let mut returning = Vec::new();
    players::each_in_turn(g, &accepted, |g, opponent| {
        returning.extend(choose_creature_card(g, opponent, item.object)?.map(|card| (card, opponent, false, opponent)));
        Ok(())
    })?;
    g.put_all_onto_battlefield_by(&returning, &[])?;
    for _ in &accepted {
        you_return_a_creature(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TEMPT_WITH_IMMORTALITY };
