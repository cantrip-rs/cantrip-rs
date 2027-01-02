use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, players, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top two cards of your library face down." (CR 406.3): exiled with this artifact (CR 607.2a), and nobody may look at them.
fn exile_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, 2);
    g.exile_face_down(&cards, Some(g.linked(item)));
    Ok(())
}

/// "You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed." (CR 101.4): in turn order and shown
/// together. "If they match, sacrifice this artifact and put all cards exiled with it into their owners' hands. Otherwise, exile the
/// top card of your library face down." The sacrifice doesn't bind the rest: with the Safe gone already the cards go all the same (CR 101.3).
fn guess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let both: Vec<PlayerId> = g.state().apnap().filter(|&player| player == you || player == opponent).collect();
    let card = item.ability.card;
    let mut chosen = Vec::new();
    players::each_in_secret(g, &both, |g, player| {
        chosen.push(choose::option(g, player, item.object, card, 0..3)?);
        Ok(())
    })?;
    g.end_sentence();
    if let [one, other] = chosen[..]
        && one == other
    {
        g.sacrifice(you, &[item.object]);
        effects::return_exiled_to_hand(g, item)
    } else {
        library::exile_top_card_face_down_unseen(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    labels: &["1", "2", "3"],
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_two, "When this artifact enters, exile the top two cards of your library face down."),
        ability(
            cost("{1}").and(TAP),
            guess,
            "{1}, {T}: You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed. If they match, sacrifice this artifact and put all cards exiled with it into their owners' hands. Otherwise, exile the top card of your library face down.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::EXPERT_LEVEL_SAFE
};
