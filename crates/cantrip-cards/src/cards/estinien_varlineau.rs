use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You draw X cards and lose X life, where X is the number of your opponents who were dealt combat damage by Estinien
/// Varlineau or a Dragon this turn." (CR 120.3, 510.2, 800.4i): the opponents, those who have left the game among them, each
/// counted once, whose combat damage this turn came from this object or from a source that was a Dragon as it dealt it,
/// whoever controlled it. Dragon is a word of this ability's text (CR 612.2). X is counted once, as it resolves.
fn draw_and_lose_for_each_opponent_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let x = g
        .state()
        .opponents_ever(item.controller)
        .filter(|&opponent| {
            g.history()
                .damage_dealt()
                .any(|d| d.combat && d.target == Target::Player(opponent) && (d.source == item.object || d.chars(g).has_subtype(dragon)))
        })
        .count() as u32;
    g.draw(item.controller, x);
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            effects::plus_one_counters_on_this_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Flying]).0 }>,
            "Whenever you cast a noncreature spell, put a +1/+1 counter on Estinien Varlineau. It gains flying until end of turn.",
        ),
        triggered(
            triggers::YOUR_SECOND_MAIN_PHASE,
            draw_and_lose_for_each_opponent_hit,
            "At the beginning of your second main phase, you draw X cards and lose X life, where X is the number of your opponents who were dealt combat damage by Estinien Varlineau or a Dragon this turn.",
        ),
    ],
    ..oracle::ESTINIEN_VARLINEAU
};
