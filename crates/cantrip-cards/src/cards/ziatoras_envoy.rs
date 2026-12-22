use cantrip_api::*;
use cantrip_mechanics::{blitz, play_during_resolution, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top card of your library. You may play a land from the top of your library or cast a spell with mana value less
/// than or equal to the damage dealt from the top of your library without paying its mana cost. If you don't, put that card into
/// your hand." (CR 401.5, 305.1, 608.2g, 118.9): played or cast as this resolves, a land only as a land play this turn has left
/// (CR 305.2). The damage is the event's (`matched_damage_amount`). A card neither played nor cast goes to the hand, whatever the
/// reason (the ruling).
fn look_and_play_or_take_the_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    g.end_sentence();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
    if !play_during_resolution::may_play_worth_at_most(g, you, top, terms, true, item.matched_damage_amount(), Purpose::Play)? {
        g.end_sentence();
        g.return_to_hand(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            look_and_play_or_take_the_top,
            "Whenever this creature deals combat damage to a player, look at the top card of your library. You may play a land from the top of your library or cast a spell with mana value less than or equal to the damage dealt from the top of your library without paying its mana cost. If you don't, put that card into your hand.",
        )
        .damage_amount(),
    ],
    ways: &[blitz::way(mana("{2}{B}{R}{G}"), "Blitz {2}{B}{R}{G}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::ZIATORAS_ENVOY
};
