use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "For each token you control, create a 1/1 white Rabbit creature token." (CR 111.1, 608.2h): the tokens you control are
/// counted once as this resolves, any kind of token, and that many Rabbits are created at once.
fn rabbit_for_each_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).token).count() as u32;
    tokens::create(g, item.controller, &tokens::RABBIT, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        rabbit_for_each_token,
        "Whenever Cadira deals combat damage to a player, for each token you control, create a 1/1 white Rabbit creature token.",
    )],
    ..oracle::CADIRA_CALLER_OF_THE_SMALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::RABBIT];
