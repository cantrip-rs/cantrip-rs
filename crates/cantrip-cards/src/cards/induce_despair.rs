use cantrip_api::*;
use cantrip_mechanics::{behold, pump, reveal_cost, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn, where X is the revealed card's mana value." The card is the one the additional
/// cost revealed; its mana value is read as the spell resolves (CR 202.3, 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let revealed = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    let x = revealed.map_or(0, |card| g.mana_value(card)) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    // As an additional cost to cast this spell, reveal a creature card from your hand.
    additional_cost: Some(reveal_cost::reveal_a_card(behold::creature, "creature card")),
    ..oracle::INDUCE_DESPAIR
};
