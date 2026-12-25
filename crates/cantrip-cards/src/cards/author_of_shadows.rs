use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Choose a nonland card" (CR 608.2d): one of the nonland cards exiled this way, not one fewer; none only when there is none (CR 609.3).
const NONLAND_CHOICE: Selection = Selection::of(select::as_many_as_can(1), &[select::NONLAND]).called("nonland");

/// "When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this way. You may cast that card for
/// as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell" (CR 406.3,
/// 601.3, 609.4b): every card of each opponent's graveyard leaves together, face up; the controller chooses one nonland card
/// among them, which the controller may cast for as long as it stays in exile, spending mana as though it were any color.
fn exile_opponents_graveyards_and_choose_a_nonland_to_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut graveyards = Vec::new();
    for opponent in g.state().opponents(you).collect::<Vec<_>>() {
        graveyards.extend(g.state().graveyard_cards(opponent));
    }
    let exiled: Vec<ObjectId> = g.exile_all(&graveyards).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Play, exiled, NONLAND_CHOICE)?;
    for card in chosen {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, you, PlayGrant { any_color: true, expiry: Expiry::Never, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_opponents_graveyards_and_choose_a_nonland_to_cast,
        "When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this way. You may cast that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.",
    )],
    ..oracle::AUTHOR_OF_SHADOWS
};
