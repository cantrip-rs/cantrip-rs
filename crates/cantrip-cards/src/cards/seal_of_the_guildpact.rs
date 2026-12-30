use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each spell you cast costs {1} less to cast for each of the chosen colors it is" (CR 601.2f, 118.7a): only generic mana is taken
/// off. A Seal with no colors chosen takes nothing off (CR 607.5a).
fn spells_cost_less_for_each_chosen_color(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) {
        return CostDelta::NONE;
    }
    let Some(chosen) = q.state().chosen_colors(q.text_linked(source)) else { return CostDelta::NONE };
    let colors = q.chars(spell).colors;
    CostDelta::less(chosen.iter().filter(|&color| colors.has(color)).count() as u32)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_two_colors),
    cost_changes: &[spells_cost_less_for_each_chosen_color],
    ..oracle::SEAL_OF_THE_GUILDPACT
};
