use cantrip_api::*;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

/// "Return target permanent card from your graveyard to the battlefield, then distribute four +1/+1 counters among any number of
/// creatures and/or Vehicles target player controls." (CR 608.2b-d, 122.1): the card and the player are targeted as the spell is
/// cast; the creatures and Vehicles are not targets and are chosen as it resolves (the ruling), after the card has entered, so it
/// may be among them. Either target illegal, the other part is still done.
fn return_then_distribute(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    g.end_sentence();
    if let Some(player) = targets::player(g, item, 1) {
        let among: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| targets::creature_or_vehicle(g, id)).collect();
        let puts = counters::choose_shares_among_any_number(g, item.controller, item.object, &among, CounterKind::PlusOne, 4)?;
        g.add_counters_together(&puts);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD, targets::PLAYER], return_then_distribute),
    ..oracle::INVOKE_JUSTICE
};
