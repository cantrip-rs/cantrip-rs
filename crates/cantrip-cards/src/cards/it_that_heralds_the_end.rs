use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Colorless spells you cast with mana value 7 or greater cost {1} less to cast." (CR 601.2f, 118.7a, 202.2, 202.3): only its
/// controller's spells, judged on the spell's colors and mana value as it is cast (an {X} in its cost counting as the X chosen),
/// and generic mana only. The mana value is unchanged.
fn big_colorless_spells_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.chars(spell).colors.is_empty() && q.mana_value(spell) >= 7 {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[big_colorless_spells_cost_1_less],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_colorless_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other colorless creatures you control get +1/+1.",
    )],
    ..oracle::IT_THAT_HERALDS_THE_END
};
