use cantrip_api::*;
use cantrip_mechanics::{behold, reveal_cost};
use cantrip_oracle as oracle;

/// "A colorless creature card" (CR 105.2c).
fn colorless_creature_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    behold::creature(q, asker, id) && q.chars(id).colors.is_empty()
}

/// "Exile each creature and planeswalker with mana value less than the revealed card's mana value." (CR 608.2h, 202.3): the
/// card the additional cost revealed, read as the spell resolves, as it last existed in the hand if it has left.
fn exile_the_lesser(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    let limit = revealed.map_or(0, |card| g.mana_value(card));
    let exiled: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker)) && g.mana_value(id) < limit)
        .collect();
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_the_lesser),
    // As an additional cost to cast this spell, reveal a colorless creature card from your hand.
    additional_cost: Some(reveal_cost::reveal_a_card(colorless_creature_card, "colorless creature card")),
    ..oracle::CALAMITY_OF_THE_TITANS
};
