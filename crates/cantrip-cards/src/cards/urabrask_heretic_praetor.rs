use cantrip_api::*;
use cantrip_mechanics::{library, replacements, triggers};
use cantrip_oracle as oracle;

/// "The next time they would draw a card this turn, instead they exile the top card of their library. They may play it this turn." (CR
/// 614.1a, 121.6): an effect about the player whose upkeep it is, which their first draw after it uses up.
fn replace_their_next_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kind = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: item.subject.player() };
    g.add_player_effect(item.controller, item.object, kind, Duration::EndOfTurn);
    Ok(())
}

fn that_player_draws(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if q.replacement_player() == Some(d.player))
}

fn they_exile_the_top_card(g: &mut dyn Game, _: &Asker, _: ObjectId, draws: &[Replaced]) -> Vec<Together> {
    for draw in draws {
        if let Proposal::Draw(d) = draw.before {
            library::exile_top_play_this_turn(g, d.player, 1);
        }
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            library::exile_top_card_play_this_turn,
            "At the beginning of your upkeep, exile the top card of your library. You may play it this turn.",
        ),
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            replace_their_next_draw,
            "At the beginning of each opponent's upkeep, the next time they would draw a card this turn, instead they exile the top card of their library. They may play it this turn.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Draw,
        that_player_draws,
        |q, asker, _, proposal| replacements::instead_of_drawing(q, asker, proposal),
        "instead, they exile the top card of their library and may play it this turn",
    )
    .once()
    .then(they_exile_the_top_card)
    .text("The next time they would draw a card this turn, instead they exile the top card of their library. They may play it this turn.")],
    ..oracle::URABRASK_HERETIC_PRAETOR
};
