use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Each player draws X cards." (CR 121.2c)
fn each_player_draws_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_draws_that_many(g, u32::from(item.x));
    Ok(())
}

/// "Each player mills X cards." (CR 701.17a, 101.4)
fn each_player_mills_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::each_player_mills(g, u32::from(item.x));
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(each_player_draws_x, "Each player draws X cards."),
    mode(each_player_mills_x, "Each player mills X cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FASCINATION };
