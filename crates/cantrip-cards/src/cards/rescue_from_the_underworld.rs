use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Return that card and the sacrificed card to the battlefield under your control at the beginning of your next upkeep. Exile Rescue
/// from the Underworld." The delayed ability is about the target and the card the creature sacrificed for this spell became (CR
/// 603.7c, 400.7j), wherever in public view that is - the graveyard, or the exile or command zone a replacement sent it to (the
/// rulings). A sacrificed token has ceased to exist (CR 111.7).
fn return_both_at_your_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut cards: Vec<ObjectId> = targets::object(g, item, 0).into_iter().collect();
    let sacrificed: Vec<ObjectId> = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).collect();
    for creature in sacrificed {
        cards.extend(g.found_all_after_move(creature).into_iter().filter(|&card| !matches!(g.obj(card).zone.kind(), ZoneKind::Hand | ZoneKind::Library)));
    }
    delayed::at_your_next_upkeep_about(g, item, 0, &cards);
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_both_at_your_next_upkeep),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    delayed: &[delayed_trigger(
        delayed::return_carried_under_your_control,
        "Return that card and the sacrificed card to the battlefield under your control at the beginning of your next upkeep.",
    )],
    ..oracle::RESCUE_FROM_THE_UNDERWORLD
};
