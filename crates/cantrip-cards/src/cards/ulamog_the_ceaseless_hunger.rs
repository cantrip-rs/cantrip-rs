use cantrip_api::*;
use cantrip_mechanics::triggers::{CAST_THIS_SPELL, THIS_ATTACKS};
use cantrip_mechanics::{targets, top_of_library};
use cantrip_oracle as oracle;

/// "When you cast this spell, exile two target permanents": those still legal as it resolves are exiled together, face up
/// (CR 608.2b, 701.13a).
fn exile_the_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&targets::legal_objects(g, item));
    Ok(())
}

/// "Whenever Ulamog attacks, defending player exiles the top twenty cards of their library": the player it attacked
/// (CR 508.5), the cards leaving together, face up; a library of fewer cards is exiled whole (CR 701.13a).
fn defending_player_exiles_top_twenty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.defending_player(item.object) {
        let top = top_of_library(g, player, 20);
        g.exile_all(&top);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CAST_THIS_SPELL, exile_the_targets, "When you cast this spell, exile two target permanents.")
            .targets(&[targets::PERMANENT.between(2, 2)]),
        triggered(
            THIS_ATTACKS,
            defending_player_exiles_top_twenty,
            "Whenever Ulamog attacks, defending player exiles the top twenty cards of their library.",
        ),
    ],
    ..oracle::ULAMOG_THE_CEASELESS_HUNGER
};
