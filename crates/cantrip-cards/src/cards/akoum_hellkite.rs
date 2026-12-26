use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::LANDFALL_ABOUT_THAT_LAND;
use cantrip_oracle as oracle;

/// "Landfall \u{2014} Whenever a land you control enters, this creature deals 1 damage to any target. If that land is a Mountain,
/// this creature deals 2 damage instead." The target is chosen as the trigger goes on the stack (CR 603.3d); whether the land was a
/// Mountain is read from its last known characteristics if it has left (CR 608.2h), the word read through this creature's own words (CR 612.2).
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(land) = item.subject
        && g.chars(land).has_subtype(g.words(item.object).subtype(Subtype::Mountain))
    {
        effects::damage_first_target::<2>(g, item)
    } else {
        effects::damage_first_target::<1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL_ABOUT_THAT_LAND,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, this creature deals 1 damage to any target. If that land is a Mountain, this creature deals 2 damage instead.",
    )
    .targets(&[targets::ANY])],
    ..oracle::AKOUM_HELLKITE
};
