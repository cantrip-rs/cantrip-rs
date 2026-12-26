use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to copy that spell?", "You may choose new targets for the copy", "Pay {cost}", "Don't pay");

/// "You may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it
/// gains haste and [the gained ability]." (CR 118.12, 707.10): paid once at most. The copy gains both by an effect, which goes on applying
/// to the token it becomes (CR 400.7a, 611.2a); neither is part of its copiable values, so a copy of the token has neither.
fn may_pay_to_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U/R}"), &PAY)? {
        return Ok(());
    }
    let gained = AbilityRef::delayed(g.card_id(&CARD), 0);
    let copies = g.copy_spell_times(spell, item.controller, true, 1)?;
    g.one_instruction(&mut |g| {
        for &copy in &copies {
            if targets::is_permanent_card(&g.chars(copy)) {
                effects::gain_haste(g, item.object, copy);
                g.add_effect(item.object, copy, EffectKind::AddAbility(gained), Duration::Indefinite);
            }
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        may_pay_to_copy,
        "Whenever you cast a spell from anywhere other than your hand, you may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it gains haste and \"At the beginning of your end step, sacrifice this permanent.\" (A copy of a permanent spell becomes a token.)",
    )],
    delayed: &[triggered(triggers::YOUR_END_STEP, effects::sacrifice_self, "At the beginning of your end step, sacrifice this permanent.")],
    ..oracle::MIZZIX_REPLICA_RIDER
};
