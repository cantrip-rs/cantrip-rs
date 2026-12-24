use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Treasure token. Then you may discard a card. If you do, draw a card." (CR 111.10a, 701.9a, 608.2c)
fn treasure_then_rummage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_treasure(g, item.controller)?;
    g.end_sentence();
    effects::may_discard_to_draw(g, item, 1)
}

fn land_or_battle(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Land) || q.chars(card).is(CardType::Battle))
}

/// "A land or battle card" (CR 205.2a), which a search may leave unfound (CR 701.23b).
const LAND_OR_BATTLE_CARD: Selection = Selection::of(select::up_to(1), &[select::part(&(land_or_battle as SelectFn), 0, "")]).called("land or battle");

/// "You may discard a card. If you do, search your library for a land or battle card, reveal it, put it into your hand, then
/// shuffle." (CR 701.9a, 701.23a)
fn discard_to_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        library::find_to_hand(g, item.controller, item.object, LAND_OR_BATTLE_CARD, true)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        discard_to_search,
        "When this creature enters, you may discard a card. If you do, search your library for a land or battle card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::TRUGA_CLIFFCHARGER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        treasure_then_rummage,
        "When this Siege enters, create a Treasure token. Then you may discard a card. If you do, draw a card.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ERGAMON
};
