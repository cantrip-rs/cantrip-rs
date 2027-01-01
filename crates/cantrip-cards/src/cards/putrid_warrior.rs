use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each player gains 1 life" (CR 119.3): every player still in the game, as one event.
fn each_player_gains_one(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let gains: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: 1 }).collect();
    g.together(&gains);
    Ok(())
}

/// Choose one (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(effects::each_player_loses_life::<1>, "Each player loses 1 life."),
    mode(each_player_gains_one, "Each player gains 1 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_DEALS_DAMAGE,
        &MODAL,
        "Whenever this creature deals damage, choose one \u{2014}\n\u{2022} Each player loses 1 life.\n\u{2022} Each player gains 1 life.",
    )],
    ..oracle::PUTRID_WARRIOR
};
