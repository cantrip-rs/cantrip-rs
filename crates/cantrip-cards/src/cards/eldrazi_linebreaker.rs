use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control gains haste and gets +X/+0 until end of turn, where X is the number of Eldrazi you control" (CR 611.2a,
/// 608.2h): X is every permanent you control that is an Eldrazi, counted once as the ability resolves, the creature type read through
/// the words of this creature's text (CR 612.2).
fn haste_and_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eldrazi = g.words(item.object).subtype(Subtype::Eldrazi);
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(eldrazi)).count();
    effects::target_creature_gets_and_gains(g, item, count as i32, 0, Keyword::Haste)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        haste_and_plus_x,
        "At the beginning of combat on your turn, target creature you control gains haste and gets +X/+0 until end of turn, where X is the number of Eldrazi you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::ELDRAZI_LINEBREAKER
};
