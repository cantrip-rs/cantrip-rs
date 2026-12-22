use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{plus_pt, plus_per_artifact_you_control};
use cantrip_oracle as oracle;

/// "Equipped creature gets +X/+1, where X is the number of artifacts you control." (CR 613.4c): the artifacts counted under the
/// controller of this Equipment, this Equipment itself among them (CR 109.5); the +1 toughness is flat, not per artifact.
fn plus_artifacts_power_and_one_toughness(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    plus_per_artifact_you_control::<1, 0>(view, source, chars);
    plus_pt::<0, 1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_artifacts_power_and_one_toughness, "Equipped creature gets +X/+1, where X is the number of artifacts you control.")],
    ..oracle::CRANIAL_RAM
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
