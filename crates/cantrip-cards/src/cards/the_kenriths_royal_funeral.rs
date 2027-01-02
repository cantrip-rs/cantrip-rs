use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target legendary creature card from your graveyard" (CR 115.1).
fn legendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Exile up to two target legendary creature cards from your graveyard. You draw X cards and you lose X life, where X is the
/// greatest mana value among cards exiled this way." (CR 608.2b, 608.2c, 607.2a): the legal targets are exiled together, with
/// this enchantment; with nothing exiled X is 0.
fn exile_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    let exiled = g.exile_with(&cards, g.linked(item), false);
    let x = exiled.iter().map(|&card| g.mana_value(card)).max().unwrap_or(0);
    g.draw(item.controller, x);
    g.lose_life(item.controller, x as i32);
    Ok(())
}

/// "Legendary spells you cast cost {1} less to cast for each card exiled with The Kenriths' Royal Funeral." (CR 601.2f, 118.7a,
/// 607.2a): the cards still exiled with it as the total cost is determined; only generic mana is taken off, and the mana value
/// is unchanged (the rulings).
fn legendary_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || !q.chars(spell).supertypes.legendary {
        return CostDelta::NONE;
    }
    CostDelta::less(q.exiled_with(q.text_linked(source)).len() as u32)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[legendary_spells_cost_less],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_and_draw,
        "When The Kenriths' Royal Funeral enters, exile up to two target legendary creature cards from your graveyard. You draw X cards and you lose X life, where X is the greatest mana value among cards exiled this way.",
    )
    .targets(&[up_to(2, legendary_creature_card_in_your_graveyard)])],
    ..oracle::THE_KENRITHS_ROYAL_FUNERAL
};
