use cantrip_api::*;
use cantrip_mechanics::{library, same_name, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile the top three cards of target opponent's library face down." This creature's controller may look at them, and a shorter
/// library gives what it has (CR 609.3).
fn exile_three_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        library::exile_top_face_down_with_this(g, item, opponent, 3);
    }
    Ok(())
}

/// "Turn all cards exiled with this creature face up. Counter all spells with those names." (CR 607.2a, 201.2a) The cards are those
/// exiled with the creature that was sacrificed, both halves' names of a split card (the ruling) among theirs. Every spell on the
/// stack with one of the names is countered, whoever controls it, all by one instruction (CR 608.2c).
fn turn_up_and_counter_spells_with_those_names(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    g.turn_exiled_face_up(&cards);
    g.end_sentence();
    let spells: Vec<(ObjectId, usize)> = g
        .state()
        .stack
        .iter()
        .enumerate()
        .filter(|(_, i)| i.kind == StackKind::Spell && cards.iter().any(|&card| same_name(g, card, i.object)))
        .map(|(at, i)| (i.object, at))
        .collect();
    g.counter_items(&spells);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            exile_three_face_down,
            "Whenever this creature becomes tapped, exile the top three cards of target opponent's library face down.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{U}").and(SACRIFICE_THIS),
            turn_up_and_counter_spells_with_those_names,
            "{U}, Sacrifice this creature: Turn all cards exiled with this creature face up. Counter all spells with those names.",
        ),
    ],
    ..oracle::GRIMOIRE_THIEF
};
