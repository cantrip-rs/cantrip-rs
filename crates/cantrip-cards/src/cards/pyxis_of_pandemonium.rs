use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Each player exiles the top card of their library face down" (CR 406.3, 101.4): all of them together, exiled with this artifact (CR
/// 607.2a), and no player may look at them (the ruling).
fn each_player_exiles_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::top_card_of_each_library(g);
    g.exile_face_down(&cards, Some(g.linked(item)));
    Ok(())
}

/// "Each player turns face up all cards they own exiled with this artifact, then puts all permanent cards among them onto the
/// battlefield" (CR 101.4, 110.4a, 607.2a): the permanent cards enter together, each under its owner's control; the others stay exiled
/// face up.
fn open(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    g.turn_exiled_face_up(&cards);
    g.end_sentence();
    let permanents: Vec<(ObjectId, PlayerId)> =
        cards.into_iter().filter(|&card| targets::is_permanent_card(&g.chars(card))).map(|card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield(&permanents)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, each_player_exiles_the_top_card, "{T}: Each player exiles the top card of their library face down."),
        ability(
            cost("{7}").and(TAP).and(SACRIFICE_THIS),
            open,
            "{7}, {T}, Sacrifice this artifact: Each player turns face up all cards they own exiled with this artifact, then puts all permanent cards among them onto the battlefield.",
        ),
    ],
    ..oracle::PYXIS_OF_PANDEMONIUM
};
