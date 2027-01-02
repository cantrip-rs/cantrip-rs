use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, create a Blood token." (CR 510.2, 603.2, 111.10g): one Blood token
/// for each such event, under the ability's controller; damage to a creature or a planeswalker does not count.
/// "Trample" (CR 702.19b) is the keyword in the content JSON; the excess damage it sends to the player is combat damage to a player.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| tokens::create_blood(g, item.controller),
        "Whenever this creature deals combat damage to a player, create a Blood token.",
    )],
    ..oracle::BELLIGERENT_GUEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
