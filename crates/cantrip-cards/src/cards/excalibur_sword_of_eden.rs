use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip_quality};
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the total mana value of historic permanents you control." (CR 601.2f,
/// 118.7a, 700.6, 202.3): counted as the total cost is determined, over the permanents the caster controls; only the generic
/// part of the cost is reduced.
fn less_by_historic_mana_value(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let total: u32 = q.permanents_of(player).into_iter().filter(|&id| triggers::is_historic(q, id)).map(|id| q.mana_value(id)).sum();
    CostDelta::less(total)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_historic_mana_value],
    abilities: &[
        equip_quality(mana("{2}"), &[targets::LEGENDARY_CREATURE_YOU_CONTROL], "Equip legendary creature {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature has vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<10, 0>, "Equipped creature gets +10/+0.").continues(),
    ],
    ..oracle::EXCALIBUR_SWORD_OF_EDEN
};
