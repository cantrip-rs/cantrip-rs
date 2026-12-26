use cantrip_api::*;
use cantrip_mechanics::{copy, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell with mana value 5 or greater" (CR 601.2i, 202.3e), about that spell.
fn spell_with_mana_value_five_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_with_mana_value_at_least::<5>(q, me, event)?;
    triggers::you_cast_a_spell_about_it(q, me, event)
}

/// "Each opponent reveals the top card of their library. If any of those cards shares a card type with that spell, copy that spell, you
/// may choose new targets for the copy, and each opponent draws a card. Otherwise, you draw a card." (CR 701.20a, 205.2a, 707.10): one
/// copy however many cards share a type. The spell is read as it last was if it has left the stack (CR 608.2h).
fn reveal_then_copy_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().turn_order_from(g.state().turn.active).filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    let mut shares = false;
    for &opponent in &opponents {
        let top = top_of_library(g, opponent, 1);
        g.reveal(opponent, &top);
        shares |= top.iter().any(|&card| select::objects_share_a_card_type(&*g, &[spell, card]));
    }
    if !shares {
        g.draw(item.controller, 1);
        return Ok(());
    }
    copy::copy_the_cast_spell(g, item)?;
    for opponent in opponents {
        g.draw(opponent, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, spell_with_mana_value_five_or_greater),
        reveal_then_copy_or_draw,
        "Whenever you cast a spell with mana value 5 or greater, each opponent reveals the top card of their library. If any of those cards shares a card type with that spell, copy that spell, you may choose new targets for the copy, and each opponent draws a card. Otherwise, you draw a card. (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::GANDALF_WESTWARD_VOYAGER
};
