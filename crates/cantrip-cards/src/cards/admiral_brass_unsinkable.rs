use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Pirate creature card from your graveyard" (CR 115.1, 205.3m).
const PIRATE_CREATURE_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(|q, asker, t| {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Pirate])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature))
});

const ASK: Question = Question::new(
    "ReturnPirateWithFinality",
    "return the target Pirate creature card to the battlefield?",
    "It returns with a finality counter, base power and toughness 4/4, and haste until end of turn",
    "Return it",
    "Don't",
);

/// "It has base power and toughness 4/4" (CR 611.2e, 613.4b, 611.2a): no duration is printed, so it lasts as long as the permanent does.
static WITH_BASE_FOUR_FOUR: EntersAs = EntersAs { power_toughness: Some((4, 4)), ..EntersAs::NONE };

/// "You may return target Pirate creature card from your graveyard to the battlefield with a finality counter on it. It has base
/// power and toughness 4/4. It gains haste until end of turn." (CR 122.6, 608.2b, 702.10).
fn may_return_pirate_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may_enter(g, item.controller, item.object, &[(card, item.controller)], Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let returned = g.put_all_onto_battlefield_becoming(&[(card, item.controller)], item, &WITH_BASE_FOUR_FOUR, &[(CounterKind::Finality, 1)])?;
    g.end_sentence();
    instruction(g, |g| {
        for pirate in returned {
            g.add_effect(item.object, pirate, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<4>, "When Admiral Brass enters, mill four cards."),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            may_return_pirate_with_finality,
            "At the beginning of combat on your turn, you may return target Pirate creature card from your graveyard to the battlefield with a finality counter on it. It has base power and toughness 4/4. It gains haste until end of turn.",
        )
        .targets(&[PIRATE_CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::ADMIRAL_BRASS_UNSINKABLE
};
