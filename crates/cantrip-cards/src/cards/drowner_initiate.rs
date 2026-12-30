use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills two cards." (CR 603.5, 118.12).
fn pay_1_to_mill_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_QUESTION)?;
    g.end_sentence();
    if paid {
        effects::target_player_mills::<2>(g, item)?;
    }
    Ok(())
}

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Blue as u8 }>),
        pay_1_to_mill_target_player,
        "Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DROWNER_INITIATE
};
