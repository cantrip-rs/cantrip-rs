use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Prevent the next two damage to the ability's controller this turn (CR 615.7).
fn prevent_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::Next(2));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), prevent_damage, "{W}, {T}: Prevent the next 2 damage that would be dealt to you this turn."),
        ability(
        cost("{B}").and(TAP),
        effects::target_creature_gets::<-1, -1>,
        "{B}, {T}: Target creature gets -1/-1 until end of turn.",
    ).targets(&[targets::CREATURE]),
    ],
    granted_preventions: &[GrantedPreventionDef { hint: "prevents up to 2 damage", ..prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to you this turn.") }],
    ..oracle::ESPER_BATTLEMAGE
};
