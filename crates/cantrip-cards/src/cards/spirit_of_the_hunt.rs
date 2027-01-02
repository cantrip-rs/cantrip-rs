use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Wolf or a Werewolf gets +0/+3 until end of turn." (CR 611.2c, 608.2h, 612.2): the
/// creatures are those there as this resolves, and both types are words of this card's text. One bonus for a creature that is
/// both.
fn wolves_and_werewolves_get_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    effects::pump_creatures_where(g, this, |g, id| id != this && g.controller(id) == you && targets::is_wolf_or_werewolf(g, this, id), 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        wolves_and_werewolves_get_toughness,
        "When this creature enters, each other creature you control that's a Wolf or a Werewolf gets +0/+3 until end of turn.",
    )],
    ..oracle::SPIRIT_OF_THE_HUNT
};
