use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you lose a coin flip" (CR 705.2): a flip you called wrong; one that only looks for heads is lost by no one.
fn you_lose_a_flip(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CoinFlipped { player, result: CoinFlip::Lost, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::FlipACoin,
            "Cumulative upkeep—Flip a coin. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(when_asked(EventMask::COIN_FLIPPED, triggers::you_win_a_flip), effects::damage_first_target::<1>, "Whenever you win a coin flip, this creature deals 1 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(when_asked(EventMask::COIN_FLIPPED, you_lose_a_flip), effects::damage_first_target::<1>, "Whenever you lose a coin flip, this creature deals 1 damage to any target of an opponent's choice.")
            .targets(&[targets::ANY.of_an_opponents_choice()]),
    ],
    ..oracle::KARPLUSAN_MINOTAUR
};
