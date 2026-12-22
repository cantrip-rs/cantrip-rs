use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you control a black permanent" (CR 603.4): asked as the ability would trigger and again as it resolves, so losing the only
/// black permanent in response stops it. "Black" is a word of this card's text, which an effect may change (CR 612.2).
fn you_control_a_black_permanent(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_loses_n_life_you_gain_n::<2>,
        "When this creature enters, if you control a black permanent, target player loses 2 life and you gain 2 life.",
    )
    .targets(&[targets::PLAYER])
    .condition(you_control_a_black_permanent)],
    ..oracle::PARASITIC_STRIX
};
