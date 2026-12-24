use cantrip_api::*;
use cantrip_mechanics::triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER;
use cantrip_oracle as oracle;

static PAY_TWO_TO_DRAW: Question = Question::new("DrawCard", "pay {cost} to draw a card?", "", "Pay {cost}", "Don't pay");

/// "That player may pay {2}. If the player does, they draw a card." (CR 603.2, 118.12a, 121.1, 608.2d): as the trigger resolves,
/// the player who cast the spell (`StackItem::subject`) decides whether to pay {2} from their own mana, whoever controls this
/// enchantment; only if they paid do they draw. The decision and the payment belong to the caster, not the controller.
fn caster_may_pay_two_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    if g.may_pay(g.item_asker(item, caster), item.object, cost("{2}"), &PAY_TWO_TO_DRAW)? {
        g.draw(caster, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        caster_may_pay_two_to_draw,
        "Whenever a player casts a spell, that player may pay {2}. If the player does, they draw a card.",
    )],
    ..oracle::UNIFYING_THEORY
};
