use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player_for_amount;
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player, create that many Treasure tokens" (CR 510.2, 603.2):
/// one trigger for each creature, making as many Treasures as that creature dealt.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player_for_amount),
        tokens::create_that_many_treasures,
        "Whenever a creature you control deals combat damage to a player, create that many Treasure tokens.",
    )],
    ..oracle::OLD_GNAWBONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
