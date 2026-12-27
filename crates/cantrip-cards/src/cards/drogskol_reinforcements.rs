use cantrip_api::*;
use cantrip_mechanics::{lands, melee, statics};
use cantrip_oracle as oracle;

/// "Prevent all noncombat damage that would be dealt to Spirits you control" (CR 615.1, 120.2a): damage that is not combat damage,
/// to a permanent you control that is a Spirit, a creature or not (CR 109.2), this one included.
fn noncombat_to_spirits_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    !d.combat
        && matches!(d.target, Target::Object(id) if q.is_on_battlefield(id)
            && q.controller(id) == asker.controller
            && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Spirit)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[melee::TRIGGER],
    delayed: &[melee::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>,
        statics::grant_delayed_ability,
        "Other Spirits you control have melee.",
    )],
    preventions: &[PreventionDef {
        hint: "prevents all noncombat damage that would be dealt to Spirits you control",
        applies: noncombat_to_spirits_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::DROGSKOL_REINFORCEMENTS
};
