use cantrip_api::*;
use cantrip_mechanics::{effects, hand, players::opponents_with_three_or_more_poison_counters, triggers};
use cantrip_oracle as oracle;

/// "If an opponent has three or more poison counters": the intervening "if" (CR 603.4), asked as it triggers and as it resolves.
fn an_opponent_is_corrupted(q: &dyn Query, asker: &Asker) -> bool {
    !opponents_with_three_or_more_poison_counters(q, asker.controller).is_empty()
}

/// "Draw a card, then you may put a land card from your hand onto the battlefield." (CR 608.2c): the land is chosen from the hand
/// the draw left, and is put, not played (CR 305.2).
fn draw_then_may_put_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c: &Chars| c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // One trigger for the whole batch of combat damage, however many creatures and players (CR 510.2, 603.2c).
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::proliferate,
            "Whenever one or more creatures you control deal combat damage to one or more players, proliferate.",
        )
        .once_per_batch(),
        triggered(
            triggers::YOUR_END_STEP,
            draw_then_may_put_a_land,
            "Corrupted \u{2014} At the beginning of your end step, if an opponent has three or more poison counters, draw a card, then you may put a land card from your hand onto the battlefield.",
        )
        .condition(an_opponent_is_corrupted),
    ],
    ..oracle::CONTAMINANT_GRAFTER
};
