use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Two coins flipped at once for how they land (CR 705.2): nobody wins or loses them. One of each gives it nothing.
fn flip_two_coins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let heads = g.flip_coins_for_heads(item.controller, 2);
    g.end_sentence();
    if heads.iter().all(|&h| h) {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::DoubleStrike);
    } else if heads.iter().all(|&h| !h) {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Menace);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, flip_two_coins,
        "Whenever this creature attacks, flip two coins. If both coins come up heads, this creature gains double strike until end of turn. If both coins come up tails, this creature gains menace until end of turn.")],
    ..oracle::TWO_HEADED_GIANT
};
