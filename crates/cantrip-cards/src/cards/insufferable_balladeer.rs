use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls can't block this turn. Goad it." The two sentences are two changes: the sentence
/// break (`Game::end_sentence`) keeps the can't-block and the goad apart, as Coronation of Chaos does.
fn cant_block_then_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_cant_block_this_turn(g, item)?;
    g.end_sentence();
    goad::goad_first_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, cant_block_then_goad, "Vicious Mockery — When this creature enters, target creature an opponent controls can't block this turn. Goad it.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::INSUFFERABLE_BALLADEER
};
