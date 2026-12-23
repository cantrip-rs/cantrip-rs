use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics};
use cantrip_oracle as oracle;

/// "Sacrifice an Aura" (CR 303.4): an Aura you control, attached to this creature or not (Gatherer of Graces ruling).
fn aura(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(Subtype::Aura)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_aura_attached::<1, 1>,
        "This creature gets +1/+1 for each Aura attached to it.",
    )],
    abilities: &[ability(
        Cost::sacrifice(1, aura),
        regenerate::this_effect,
        "Sacrifice an Aura: Regenerate this creature.",
    )],
    ..oracle::GATHERER_OF_GRACES
};
