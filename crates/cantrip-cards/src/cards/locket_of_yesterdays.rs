use cantrip_api::*;
use cantrip_mechanics::same_name;
use cantrip_oracle as oracle;

/// "Spells you cast cost {1} less to cast for each card with the same name as that spell in your graveyard." (CR 601.2f, 118.7a,
/// 201.2a): the names the spell has, generic mana only. The spell never counts itself, though it is offered from the graveyard
/// (ruling 2006-09-25).
fn one_less_for_each_card_of_the_name(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) {
        return CostDelta::NONE;
    }
    CostDelta::less(q.graveyard_of(player).iter().filter(|&&card| card != spell && same_name(q, card, spell)).count() as u32)
}

pub static CARD: CardDef = CardDef { cost_changes: &[one_less_for_each_card_of_the_name], ..oracle::LOCKET_OF_YESTERDAYS };
