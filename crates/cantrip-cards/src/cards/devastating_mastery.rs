use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "If the {2}{W}{W} cost was paid, an opponent chooses up to two nonland permanents they control and returns them to their owner's
/// hand. Destroy all nonland permanents." (CR 118.9, 608.2c-d): the opponent is one of your choice as this resolves (the ruling).
/// What they chose is in hand before the rest are destroyed at once. A copy of the spell was cast by the same way (CR 707.10).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = |g: &dyn Game, ids: Vec<ObjectId>| -> Vec<ObjectId> { ids.into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect() };
    if item.way == 1
        && let Some(opponent) = choose::an_opponent(g, item.controller, item.object, "returns up to two nonland permanents they control to their owner's hand", 0)?
    {
        let theirs = nonland(g, g.permanents_of(opponent));
        let rule = select::cards(select::up_to(2)).called("nonland permanent");
        let returned = choose::select(g, opponent, item.object, Purpose::ReturnToHand, theirs, rule)?;
        g.return_to_hand(&returned);
    }
    let all = nonland(g, g.state().battlefield().to_vec());
    g.destroy_all(&all);
    Ok(())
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
