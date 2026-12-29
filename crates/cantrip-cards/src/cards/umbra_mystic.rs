use cantrip_api::*;
use cantrip_mechanics::{statics, umbra_armor};
use cantrip_oracle as oracle;

/// "Auras attached to permanents you control" (CR 303.4, 613.1f): whoever controls the Aura (the ruling); a permanent of any type, an Aura
/// itself too.
fn auras_attached_to_your_permanents(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.has_subtype(Subtype::Aura)
        && q.state().obj(affected).attached_to.is_some_and(|permanent| q.controller(permanent) == q.controller(source))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        auras_attached_to_your_permanents,
        statics::grant_delayed_ability,
        "Auras attached to permanents you control have umbra armor.",
    )],
    delayed: &[given_replacement(umbra_armor::UMBRA_ARMOR, "umbra armor")],
    ..oracle::UMBRA_MYSTIC
};
