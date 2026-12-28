use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control. You may search your library and/or graveyard for a card named Gideon, the Oathsworn,
/// reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 122.1a, 701.23, 701.24).
fn battle_cry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_on_each_creature_you_control::<{ CounterKind::PlusOne as usize }>(g, item)?;
    let (may, ask, rule) = named_card_search!("Gideon, the Oathsworn");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], battle_cry), ..oracle::GIDEONS_BATTLE_CRY };
