use cantrip_api::*;
use cantrip_mechanics::{damage_target, history::an_opponent_lost_life, permanents_with_subtype_you_control, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "It deals X damage to up to one target creature or planeswalker, where X is the number of Vampires you control" (CR 608.2h):
/// counted as the ability resolves, the word read through this creature's text (CR 612.2).
fn damage_equal_to_vampires(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let x = permanents_with_subtype_you_control(g, item.controller, vampire);
    damage_target(g, item, 0, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_equal_to_vampires,
        "When this creature enters, if an opponent lost life this turn, it deals X damage to up to one target creature or planeswalker, where X is the number of Vampires you control.",
    )
    .condition(an_opponent_lost_life)
    .targets(&[up_to_one(targets::CREATURE_OR_PLANESWALKER.filter)])],
    ..oracle::VOLDAREN_AMBUSHER
};
