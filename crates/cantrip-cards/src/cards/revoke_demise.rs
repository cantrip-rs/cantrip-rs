use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it targets a creature card with mana value 3 or less" (CR 601.2c, 601.2f, 118.7a): judged
/// once the target is announced, as the total cost is determined; generic mana only. A card in a graveyard has the characteristics
/// it has as a card (CR 109.3), so its mana value and creature type are read from it.
fn less_if_it_targets_a_creature_card_with_mana_value_3_or_less(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let qualifies = targets.iter().filter_map(|t| t.object()).any(|card| q.chars(card).is(CardType::Creature) && q.mana_value(card) <= 3);
    if qualifies { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Return target creature card from your graveyard to the battlefield. You gain 2 life." (CR 110.2a, 608.2c): the card returns
/// under your control as the first sentence, and the life is gained as a sentence of its own. If the target is no longer legal,
/// the spell does not resolve at all (CR 608.2b).
fn return_then_gain_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_battlefield(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_gain_two_life),
    own_cost_changes: &[less_if_it_targets_a_creature_card_with_mana_value_3_or_less],
    ..oracle::REVOKE_DEMISE
};
