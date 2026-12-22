use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control is dealt damage" (CR 120.2, 603.2c): a permanent you control, this creature and a
/// planeswalker you control included. Not you, and not a permanent an opponent controls. Once for each such permanent dealt
/// damage, carrying that much (`when_dealt_damage`).
fn to_a_permanent_you_control(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(id) if q.controller(id) == me.controller)
}

/// The nightbound face, Howlpack Avenger. Nightbound comes from the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_dealt_damage(to_a_permanent_you_control),
            effects::this_deals_that_much_damage_to_target,
            "Whenever a permanent you control is dealt damage, this creature deals that much damage to any target.",
        )
        .damage_amount()
        .targets(&[targets::ANY]),
        ability(cost("{1}{R}"), effects::this_gets::<2, 0>, "{1}{R}: This creature gets +2/+0 until end of turn."),
    ],
    ..oracle::HOWLPACK_AVENGER
};

/// The daybound face, Ill-Tempered Loner. Daybound comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DEALT_DAMAGE,
            effects::this_deals_that_much_damage_to_target,
            "Whenever this creature is dealt damage, it deals that much damage to any target.",
        )
        .damage_amount()
        .targets(&[targets::ANY]),
        ability(cost("{1}{R}"), effects::this_gets::<2, 0>, "{1}{R}: This creature gets +2/+0 until end of turn."),
    ],
    back: Some(&BACK),
    ..oracle::ILL_TEMPERED_LONER
};
