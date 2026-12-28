use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it. It gains haste until your next
/// turn" (CR 611.2b, 122.1a, 608.2b): the card returns only if it is still a legal target; the counter and the haste go on the
/// creature that entered (CR 400.7), so nothing is added when it did not reach the battlefield. Rootwise Survivor and Chainer,
/// Nightmare Adept print the haste the same way.
fn return_creature_with_counter_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if g.obj(creature).zone.is(ZoneKind::Battlefield) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            effects::may_sacrifice_a_creature_when_you_do,
            "I \u{2014} You may sacrifice a creature. When you do, this Saga deals 3 damage to any target.",
        ),
        chapter(2, effects::each_player_discards_a_card, "II \u{2014} Each player discards a card."),
        chapter(
            3,
            return_creature_with_counter_and_haste,
            "III \u{2014} Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it. It gains haste until your next turn.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    delayed: &[delayed_trigger(effects::damage_first_target::<3>, "When you do, this Saga deals 3 damage to any target.").targets(&[targets::ANY])],
    ..oracle::KARDURS_VICIOUS_RETURN
};
