use cantrip_api::*;
use cantrip_mechanics::{devotion, prevention, statics};
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to attacking creatures you control" (CR 615.1): any damage, combat or not.
fn damage_to_an_attacking_creature_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if prevention::attacking_creature_you_control(q, asker, id))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        devotion::not_a_creature_below::<{ (1 << Color::Red as u8) | (1 << Color::White as u8) }, 7>(
            "As long as your devotion to red and white is less than seven, Iroas isn't a creature.",
        ),
        static_ability(Layer::Ability, statics::your_creatures, statics::have_menace, "Creatures you control have menace."),
    ],
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to attacking creatures you control",
        applies: damage_to_an_attacking_creature_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::IROAS_GOD_OF_VICTORY
};
