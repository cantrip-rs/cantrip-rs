use cantrip_api::*;
use cantrip_mechanics::{behold, reveal_cost, targets};
use cantrip_oracle as oracle;

/// "A colorless creature card" (CR 105.2c).
fn colorless_creature_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    behold::creature(q, asker, id) && q.chars(id).colors.is_empty()
}

/// "Exile target creature if its power is less than or equal to the revealed card's power." (CR 608.2h, 608.2b): both read as
/// the spell resolves, the revealed card as it last existed in the hand if it has left.
fn exile_if_no_stronger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let revealed = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    let power = revealed.and_then(|card| g.chars(card).power);
    if g.chars(creature).power.zip(power).is_some_and(|(theirs, shown)| theirs <= shown) {
        g.exile_all(&[creature]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_if_no_stronger),
    // As an additional cost to cast this spell, reveal a colorless creature card from your hand.
    additional_cost: Some(reveal_cost::reveal_a_card(colorless_creature_card, "colorless creature card")),
    ..oracle::TITANS_PRESENCE
};
