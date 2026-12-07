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

/// "Other colorless creatures you control get +1/+1." (CR 613.4c, layer 7c): every colorless creature its controller controls
/// but the source itself, judged on what the earlier layers made the object.
fn other_colorless_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && so_far.colors.is_empty()
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[big_colorless_spells_cost_1_less],
    statics: &[static_ability(
        Layer::PtModify,
        other_colorless_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other colorless creatures you control get +1/+1.",
    )],
    ..oracle::IT_THAT_HERALDS_THE_END
};
