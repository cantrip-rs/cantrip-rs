use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// The ability a permanent spell's copy gains (CR 707.9a): a definition for the copy to refer to, not a card anyone plays. It is part of
/// the copy's copiable values, so the token it becomes has it (CR 707.10f).
pub static GAINED: CardDef = CardDef {
    name: "Mizzix, Replica Rider (copy ability)",
    abilities: &[triggered(triggers::YOUR_END_STEP, effects::sacrifice_self, "At the beginning of your end step, sacrifice this permanent.")],
    ..CardDef::BLANK
};

const PAY: Question = Question::new("Pay", "pay {cost} to copy that spell?", "You may choose new targets for the copy", "Pay {cost}", "Don't pay");

/// "You may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it
/// gains haste and [the gained ability]." (CR 118.12, 707.10): paid once at most.
fn may_pay_to_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U/R}"), &PAY)? {
        return Ok(());
    }
    if !targets::is_permanent_card(&g.chars(spell)) {
        return copy::copy_the_cast_spell(g, item);
    }
    let gained = AbilityRef { card: g.card_id(&GAINED), index: 0 };
    let values = g.copiable_values(spell).with_keyword(Keyword::Haste).with_ability(gained);
    g.copy_spell_as(spell, item.controller, true, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        may_pay_to_copy,
        "Whenever you cast a spell from anywhere other than your hand, you may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it gains haste and \"At the beginning of your end step, sacrifice this permanent.\" (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::MIZZIX_REPLICA_RIDER
};

pub static EXTRA: &[&CardDef] = &[&GAINED];
