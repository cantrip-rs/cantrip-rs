use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), prevention::next_damage_to_you_this_turn::<2>, "{W}, {T}: Prevent the next 2 damage that would be dealt to you this turn."),
        ability(
        cost("{B}").and(TAP),
        effects::target_creature_gets::<-1, -1>,
        "{B}, {T}: Target creature gets -1/-1 until end of turn.",
    ).targets(&[targets::CREATURE]),
    ],
    granted_preventions: &[GrantedPreventionDef { hint: "prevents up to 2 damage", ..prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to you this turn.") }],
    ..oracle::ESPER_BATTLEMAGE
};
