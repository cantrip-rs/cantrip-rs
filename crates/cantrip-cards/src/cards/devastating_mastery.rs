use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "If the {2}{W}{W} cost was paid, an opponent chooses up to two nonland permanents they control and returns them to their owner's
/// hand. Destroy all nonland permanents." (CR 118.9, 608.2c-d): the opponent is one of your choice as this resolves (the ruling).
/// What they chose is in hand before the rest are destroyed at once. A copy of the spell was cast by the same way (CR 707.10).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.way == 1
        && let Some(opponent) = choose::an_opponent(g, item.controller, item.object, "returns up to two nonland permanents they control to their owner's hand", 0)?
    {
        let theirs = g.permanents_of(opponent).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
        let rule = select::cards(select::up_to(2)).called("nonland permanent");
        let returned = choose::select(g, opponent, item.object, Purpose::ReturnToHand, theirs, rule)?;
        g.return_to_hand(&returned);
    }
    effects::destroy_all_permanents_not_of_type::<{ CardType::Land as u8 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[way(
        cost("{2}{W}{W}"),
        ZoneKind::Hand,
        "Pay {2}{W}{W}; an opponent returns up to two nonland permanents they control to their owner's hand",
    )],
    ..oracle::DEVASTATING_MASTERY
};
