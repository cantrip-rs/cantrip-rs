use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "Activated abilities of artifacts your opponents control can't be activated" (CR 602.5, 109.2): mana abilities among them (CR
/// 605.1a), of an artifact permanent on the battlefield alone, as it is now; an artifact card in a hand or a graveyard is no artifact.
fn opposing_artifacts_cant_activate(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    !(q.is_on_battlefield(source) && q.chars(source).is(CardType::Artifact) && q.controller(source) != asker.controller)
}

fn animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_becomes_a_creature_the_size_of_its_mana_value(g, item, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "You may reveal an artifact card you own from outside the game or choose a face-up artifact card you own in exile. Put that card
/// into your hand" (CR 400.11b, 406.3): one card in all. Every card outside the game is looked at, so the question is asked, and tells
/// nobody anything, though no artifact card is among them. A card exiled face down has no characteristics (CR 406.3a), so it is no
/// artifact card to anyone.
fn fetch_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let outside = g.outside_the_game(you);
    let exiled = g.state().zone(Zone::exile(you)).iter().copied().filter(|&card| g.chars(card).is(CardType::Artifact));
    let offered: Vec<ObjectId> = outside.iter().copied().chain(exiled).collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, offered, select::ARTIFACT_CARD)?;
    if chosen.iter().any(|card| outside.contains(card)) {
        g.reveal(you, &chosen);
        g.bring_into_hand_revealed(&chosen);
    } else {
        g.return_to_hand(&chosen);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            animate,
            "+1: Until your next turn, up to one target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value.",
        )
        .targets(&[targets::NONCREATURE_ARTIFACT.optional()]),
        ability(
            loyalty(-2),
            fetch_an_artifact,
            "\u{2212}2: You may reveal an artifact card you own from outside the game or choose a face-up artifact card you own in exile. Put that card into your hand.",
        ),
    ],
    activation_rules: &[opposing_artifacts_cant_activate],
    ..oracle::KARN_THE_GREAT_CREATOR
};
