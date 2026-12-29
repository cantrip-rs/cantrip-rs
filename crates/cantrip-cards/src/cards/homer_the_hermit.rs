use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, any number of target players each mill X cards, where X is twice the number
/// of Crabs, Lobsters, Nautiluses, Starfish, and/or Trilobites you control." The count is read as the ability resolves, by its
/// controller (CR 608.2c), over every permanent they control with one of those subtypes (CR 205.3m), so Homer counts itself,
/// being a Crab. Each target player mills X at once (CR 701.17, 101.4); the targets are chosen as the trigger goes on the stack
/// (CR 603.3d).
fn mill_twice_the_sea_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kinds = [Subtype::Crab, Subtype::Lobster, Subtype::Nautilus, Subtype::Starfish, Subtype::Trilobite]
        .map(|kind| g.words(item.object).subtype(kind));
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| kinds.iter().any(|&kind| g.chars(id).has_subtype(kind)))
        .count() as u32;
    library::each_target_player_mills(g, item, 2 * count)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        mill_twice_the_sea_creatures,
        "Landfall \u{2014} Whenever a land you control enters, any number of target players each mill X cards, where X is twice the number of Crabs, Lobsters, Nautiluses, Starfish, and/or Trilobites you control.",
    )
    .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER).labelled("Players who each mill")])],
    ..oracle::HOMER_THE_HERMIT
};
