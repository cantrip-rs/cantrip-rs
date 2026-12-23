use cantrip_api::*;
use cantrip_mechanics::{choose, chosen_to_sacrifice, effects, players, triggers};
use cantrip_oracle as oracle;

const CHOOSE_A_TYPE: Question = Question::new(
    "Sacrifice",
    "choose a card type?",
    "If you do, each player sacrifices a permanent of that type",
    "Choose a card type",
    "Don't choose",
)
.no_default();

/// "You may choose a card type. If you do, each player sacrifices a permanent of their choice of that type." (CR 101.4, 205.2a, 701.21a):
/// any card type may be chosen, one no permanent has among them, and then nothing is sacrificed (the ruling). The players choose in turn
/// order from the active player, then every chosen permanent is sacrificed at once.
fn choose_a_type_each_player_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&CHOOSE_A_TYPE))? {
        return Ok(());
    }
    let card = g.card_id(&CARD);
    let labels = (0..CardType::WORDS.len() as u8).map(|i| Label::Card(card, i)).collect();
    let chosen = choose::one_of(g, you, item.object, labels)?;
    let Some(kind) = CardType::named(CardType::WORDS[chosen as usize]) else { return Ok(()) };
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut going: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let of_that_type = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(kind)).collect();
        let one = chosen_to_sacrifice(g, player, item.object, 1, of_that_type)?;
        going.extend(one.into_iter().map(|id| (player, id)));
        Ok(())
    })?;
    g.sacrifice_each(&going);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        choose_a_type_each_player_sacrifices,
        "At the beginning of your upkeep, you may choose a card type. If you do, each player sacrifices a permanent of their choice of that type.",
    )],
    labels: CardType::WORDS,
    ..oracle::WORLD_QUELLER
};
