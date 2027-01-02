use cantrip_api::*;
use cantrip_mechanics::{each_in_turn, explore, hand, triggers};
use cantrip_mechanics::select::{Count, Selection};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, each Merfolk creature you control explores." (CR 701.44a, 608.2c) The creatures
/// are the Merfolk creatures you control as this resolves, Hakbal among them; they explore one after another in the order you
/// choose, each whole before the next is chosen (CR 701.44d), so a card revealed for one is already decided by then. A creature that
/// has left the battlefield still explores; the counter goes on it only if it is on the battlefield (CR 701.44a, `explore`).
fn each_merfolk_you_control_explores(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let merfolk = g.words(item.object).subtype(Subtype::Merfolk);
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(merfolk))
        .collect();
    const NEXT: Selection = Selection::new(Count::Exactly(1)).called("creature to explore next");
    each_in_turn(g, &creatures, item.object, NEXT, explore)
}

/// "Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If you don't, draw a card." (CR
/// 603.2, 608.2c) Any land card in hand is eligible, and the choice is asked whenever the hand has a card (CR 608.2d, see
/// `hand::may_put_onto_battlefield`). You draw a card if you chose none, or one that could not be put there and is still in your hand;
/// with one a replacement sent elsewhere (Lotus Vale into the graveyard) you did (CR 118.12), and draw nothing. The same shape as Origin of the
/// Avengers' chapter II, with a land in place of a Hero.
fn put_land_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let put = hand::may_put_onto_battlefield(g, you, item.object, |c| c.is(CardType::Land))?;
    if put.is_none_or(|land| g.obj(land).zone.is(ZoneKind::Hand)) {
        g.draw(you, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            each_merfolk_you_control_explores,
            "At the beginning of combat on your turn, each Merfolk creature you control explores.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            put_land_or_draw,
            "Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If you don't, draw a card.",
        ),
    ],
    ..oracle::HAKBAL_OF_THE_SURGING_SOUL
};
