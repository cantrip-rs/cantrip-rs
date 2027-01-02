use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equipment_controlled};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each other Equipment you control." (CR 601.2f, 118.7a, 602.2b): the Equipment the
/// activating player controls as the cost is determined, this one not among them. Generic mana only.
fn cheaper_per_other_equipment(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let others = equipment_controlled(q, asker.controller).into_iter().filter(|&id| id != asker.source).count();
    CostDelta::less(others as u32)
}

const TEXT: &str = "Equipped creature gets +3/+3 and has ward {1}.";

/// "Equipped creature gets +3/+3 and has ward {1}." (CR 702.21a, 613.6): one continuous effect over two layers; the ward is this
/// Equipment's delayed ability number 0, granted to the creature it is attached to.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}. This ability costs {1} less to activate for each other Equipment you control.")
        .cost_change(cheaper_per_other_equipment)],
    delayed: &[ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)")],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, TEXT),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, TEXT).continues(),
    ],
    ..oracle::PLATE_ARMOR
};
