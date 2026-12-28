use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Enchantment spells you cast cost {1} less to cast" (CR 601.2f): only its controller's spells, judged on the spell's own
/// characteristics as it is cast; a generic reduction takes only the generic part (CR 118.7a).
fn enchantment_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Enchantment, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::type_you_control_to_graveyard::<{ CardType::Enchantment as u8 }>),
        effects::plus_one_counter_on_this,
        "Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature.",
    )],
    cost_changes: &[enchantment_spells_cost_one_less],
    ..oracle::STARFIELD_MYSTIC
};
