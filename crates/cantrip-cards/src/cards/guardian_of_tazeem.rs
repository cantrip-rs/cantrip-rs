use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::LANDFALL_ABOUT_THAT_LAND;
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, tap target creature an opponent controls. If that land is an Island, that
/// creature doesn't untap during its controller's next untap step." (CR 701.26a, 502.3, 603.6a): the target is chosen as the
/// trigger goes on the stack and tapped only if still legal as it resolves (CR 608.2b); the land is the one that entered, read
/// through its last known characteristics if it has left (CR 608.2h), the word read through Guardian's own words (CR 612). The
/// held creature is held through the next untap step of whoever controls it then (CR 502.3).
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let island = g.words(item.object).subtype(Subtype::Island);
    let on_island = matches!(item.subject, Target::Object(land) if g.chars(land).has_subtype(island));
    g.tap(creature);
    g.end_sentence();
    if on_island {
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL_ABOUT_THAT_LAND,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, tap target creature an opponent controls. If that land is an Island, that creature doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::GUARDIAN_OF_TAZEEM
};
