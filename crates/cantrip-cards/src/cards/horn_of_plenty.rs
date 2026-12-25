use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER};
use cantrip_oracle as oracle;

static PAY_ONE_TO_DRAW_LATER: Question =
    Question::new("DrawCard", "pay {cost} to draw a card at the beginning of the next end step?", "", "Pay {cost}", "Don't pay");

/// "They may pay {1}. If the player does, they draw a card at the beginning of the next end step" (CR 118.12, 603.7a, 608.2d): the
/// caster is asked and pays, and the draw is a delayed triggered ability about that player, which the horn need not outlast.
fn caster_may_pay_to_draw_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    if g.may_pay(g.item_asker(item, caster), item.object, cost("{1}"), &PAY_ONE_TO_DRAW_LATER)? {
        delayed::at_next_end_step(g, item, 0, Target::Player(caster));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        caster_may_pay_to_draw_later,
        "Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(
        effects::that_player_draws_an_additional_card,
        "Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the beginning of the next end step.",
    )],
    ..oracle::HORN_OF_PLENTY
};
