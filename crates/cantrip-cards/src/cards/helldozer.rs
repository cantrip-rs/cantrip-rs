use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this creature." (CR 602.2, 701.8, 205.4a): a nonbasic land
/// is one without the basic supertype, whatever its land types. Its supertypes are read as the ability resolves, before it is
/// destroyed; an indestructible nonbasic land still counts and untaps the creature. With the land gone the ability does nothing
/// (CR 608.2b).
fn destroy_land_and_untap_if_nonbasic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonbasic = targets::object(g, item, 0).is_some_and(|id| !g.chars(id).supertypes.basic);
    destroy_target(g, item, 0);
    g.end_sentence();
    if nonbasic {
        g.untap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}{B}").and(TAP),
        destroy_land_and_untap_if_nonbasic,
        "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this creature.",
    )
    .targets(&[targets::LAND])],
    ..oracle::HELLDOZER
};
