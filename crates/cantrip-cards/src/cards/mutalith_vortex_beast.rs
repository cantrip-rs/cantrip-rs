use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// One coin for each opponent, all flipped at once, in the order of their seats: a lost one is damage to its own opponent alone (the
/// 2022-10-07 ruling).
fn flip_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let flips = g.flip_coins(item.controller, opponents.len() as u32);
    g.end_sentence();
    g.draw(item.controller, flips.iter().filter(|&&won| won).count() as u32);
    g.end_sentence();
    let hits: Vec<_> = opponents.iter().zip(&flips).filter(|&(_, &won)| !won).map(|(&p, _)| (item.object, Target::Player(p), 3)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// Trample is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, flip_for_each_opponent,
        "Warp Vortex \u{2014} When this creature enters, flip a coin for each opponent you have. For each flip you win, draw a card. For each flip you lose, this creature deals 3 damage to that player.")],
    ..oracle::MUTALITH_VORTEX_BEAST
};
