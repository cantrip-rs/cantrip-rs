use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each creature you don't control. You may search your library and/or graveyard for a card named Liliana, Death
/// Wielder, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 122.1a, 701.23, 701.24). The
/// creatures are those of each opponent, taken as the spell resolves; a creature that arrives later is not countered.
fn influence(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    let (may, ask, rule) = named_card_search!("Liliana, Death Wielder");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], influence), ..oracle::LILIANAS_INFLUENCE };
