use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player_for_amount;
use cantrip_oracle as oracle;

/// "Create that many Treasure tokens" (CR 111.10a, 510.2): as many as the damage that creature dealt, the trigger's
/// `data[0]`, all in one event (the trigger fires only for damage above 0).
fn create_that_many_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, item.data[0], false)?;
    Ok(())
}

/// "Whenever a creature you control deals combat damage to a player, create that many Treasure tokens" (CR 510.2, 603.2):
/// one trigger for each creature, making as many Treasures as that creature dealt.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player_for_amount),
        create_that_many_treasures,
        "Whenever a creature you control deals combat damage to a player, create that many Treasure tokens.",
    )],
    ..oracle::OLD_GNAWBONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
