use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Enchantment spells you cast cost {1} less to cast" (CR 601.2f): only its controller's spells, judged on the spell's own
/// characteristics as it is cast; a generic reduction takes only the generic part (CR 118.7a).
fn enchantment_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Enchantment, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        effects::gain_life_amount::<1>,
        "Whenever you cast an enchantment spell, you gain 1 life.",
    )],
    cost_changes: &[enchantment_spells_cost_one_less],
    ..oracle::HERALD_OF_THE_PANTHEON
};
