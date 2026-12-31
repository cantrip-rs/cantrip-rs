use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Elsha deals combat damage to a player, create that many 1/1 white Monk creature tokens with prowess." (CR 111.1, 510.2):
/// as many Monks as the damage really dealt to that player, all made together. A Monk's prowess is its own (CR 111.4).
fn create_that_many_monks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MONK, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            create_that_many_monks,
            "Whenever Elsha deals combat damage to a player, create that many 1/1 white Monk creature tokens with prowess.",
        )
        .damage_amount(),
    ],
    ..oracle::ELSHA_THREEFOLD_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::MONK];
