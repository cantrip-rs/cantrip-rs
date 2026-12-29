use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select::{self, part}, targets};
use cantrip_oracle as oracle;

/// I: "It doesn't untap during its controller's untap step for as long as this Saga remains on the battlefield" (CR 611.2a). The
/// lock lasts while this Saga is on the battlefield, so it is `Duration::WhileSourceOnBattlefield`, not the
/// `WhileSourceControlled` that Ty Lee's "for as long as you control" uses. The creature is tapped as the chapter resolves
/// (CR 701.26a); with no target chosen, or the target gone, nothing happens.
fn tap_target_creature_it_doesnt_untap_while_this_saga_remains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// II: "Draw two cards." (CR 121.1)
fn draw_two_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

/// "An artifact card with mana value 5 or less", each card's own (CR 109.3).
fn artifact_card_of_mana_value_5_or_less(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Artifact) && q.mana_value(card) <= 5)
}

/// III: "You may put an artifact card with mana value 5 or less from your hand onto the battlefield." (CR 608.2d): the one card
/// chosen from the whole hand, none when there is no such card or the controller declines.
fn put_artifact_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1))
        .with(part(&(artifact_card_of_mana_value_5_or_less as SelectFn), 0, ""))
        .called("artifact card with mana value 5 or less");
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            tap_target_creature_it_doesnt_untap_while_this_saga_remains,
            "I \u{2014} Tap up to one target creature. It doesn't untap during its controller's untap step for as long as this Saga remains on the battlefield.",
        )
        .targets(&[targets::CREATURE.optional()]),
        chapter(2, draw_two_cards, "II \u{2014} Draw two cards."),
        chapter(
            3,
            put_artifact_onto_battlefield,
            "III \u{2014} You may put an artifact card with mana value 5 or less from your hand onto the battlefield.",
        ),
    ],
    ..oracle::ORIGIN_OF_IRON_MAN
};
