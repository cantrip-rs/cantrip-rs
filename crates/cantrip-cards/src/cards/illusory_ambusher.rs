use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, draw that many cards" (CR 120.3, 121.2): the damage dealt to it at once, from however
/// many sources, lethal or not (CR 120.3e as it is dealt), is the number drawn, by the creature's controller. A creature
/// dealt no damage has no such trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::draw_that_many,
        "Whenever this creature is dealt damage, draw that many cards.",
    )
    .damage_amount()],
    ..oracle::ILLUSORY_AMBUSHER
};
