use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Tana deals combat damage to a player, create that many 1/1 green Saproling creature tokens" (CR 111.1, 510.2): as
/// many Saprolings as the damage Tana really dealt to that player, all made together. Damage to a blocker does not count.
fn create_that_many_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            create_that_many_saprolings,
            "Whenever Tana deals combat damage to a player, create that many 1/1 green Saproling creature tokens.",
        )
        .damage_amount(),
    ],
    ..oracle::TANA_THE_BLOODSOWER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
