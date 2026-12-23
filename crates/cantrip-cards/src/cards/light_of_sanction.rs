use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to creatures you control by sources you control." (CR 615.1, 109.2c): the damage is
/// dealt to a creature on the battlefield you control, and its source is one you control (a spell, an ability or a permanent,
/// whatever it is, CR 109.2c) - damage from an opponent's source, to any creature, is not named.
fn damage_to_your_creature_from_your_source(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && statics::creature_you_control(q, asker, id))
        && q.controller(d.source) == asker.controller
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to creatures you control by sources you control",
        applies: damage_to_your_creature_from_your_source,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::LIGHT_OF_SANCTION
};
