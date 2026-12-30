use super::elemental_eruption::{DRAGON_ELEMENTAL, create_dragon};
use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast for each different mana value among instant and sorcery cards in your graveyard" (CR 601.2f,
/// 118.7a, 202.3): each mana value counts once however many such cards share it, counted as the cost is determined. The reduction
/// is generic mana only, so it never takes off the {U} or {R}.
fn less_for_each_different_mana_value_among_instants_and_sorceries(
    q: &dyn Query,
    _: ObjectId,
    player: PlayerId,
    _: Costed,
    _: &[Target],
) -> CostDelta {
    let mut values: Vec<u32> = q
        .state()
        .graveyard_cards(player)
        .filter(|&id| q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery))
        .map(|id| q.mana_value(id))
        .collect();
    values.sort_unstable();
    values.dedup();
    CostDelta::less(2 * values.len() as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_different_mana_value_among_instants_and_sorceries],
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::YOU_CAST_YOUR_SECOND_SPELL,
            create_dragon,
            "Whenever you cast your second spell each turn, create a 4/4 red Dragon Elemental creature token with flying and prowess.",
        ),
    ],
    ..oracle::ERIS_ROAR_OF_THE_STORM
};

pub static EXTRA: &[&CardDef] = &[&DRAGON_ELEMENTAL];
