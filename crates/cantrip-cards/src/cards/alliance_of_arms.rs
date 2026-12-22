use cantrip_api::*;
use cantrip_mechanics::{join_forces, tokens};
use cantrip_oracle as oracle;

/// "Each player creates X 1/1 white Soldier creature tokens, where X is the total amount of mana paid this way."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = join_forces::total_mana_paid(g, item)?;
    tokens::each_player_creates(g, &tokens::SOLDIER, paid)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ALLIANCE_OF_ARMS };

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
