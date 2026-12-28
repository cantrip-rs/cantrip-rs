use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// II: "Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card." (CR 701.9a,
/// 608.2b): the first target is the opponent; the choice is the noncreature, nonland cards of the revealed hand, and nothing happens if
/// the opponent is no longer a legal target.
fn opponent_discards_a_noncreature_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand_of_kind(g, item, opponent, Purpose::TakeFromHand, "noncreature, nonland", |q, card| {
        let chars = q.chars(card);
        !chars.is(CardType::Land) && !chars.is(CardType::Creature)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::destroy_first_target, "I \u{2014} Destroy target creature an opponent controls with power 2 or less.")
            .targets(&[target(targets::creature_an_opponent_controls_with_power_at_most::<2>)]),
        chapter(2, opponent_discards_a_noncreature_nonland, "II \u{2014} Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card.")
            .targets(&[targets::OPPONENT]),
        chapter(3, effects::exile_first_target_players_graveyard, "III \u{2014} Exile target opponent's graveyard.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::ELSPETHS_NIGHTMARE
};
