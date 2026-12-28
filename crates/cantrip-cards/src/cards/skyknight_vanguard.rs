use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Soldier creature token that's tapped and attacking" (CR 508.4): its controller chooses the player or
/// planeswalker it attacks, not necessarily the Vanguard's, asked only when there is a choice (the ruling). It was never declared
/// as an attacker, so nothing that triggers on attacking sees it.
fn soldier_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.card_id(&tokens::SOLDIER);
    create_attacking_of_your_choice(g, item.controller, item.object, soldier, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, soldier_tapped_and_attacking, "Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking.")],
    ..oracle::SKYKNIGHT_VANGUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
