use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// Where the card's `delayed` list has the ability the creature spell gains.
const SACRIFICE_THIS_CREATURE: u8 = 0;

/// The kinds of card the exiling stops on.
const WANTED: [CardType; 3] = [CardType::Instant, CardType::Sorcery, CardType::Creature];

/// "Target opponent exiles cards from the top of their library until they exile an instant, sorcery, or creature card. You may
/// cast that card without paying its mana cost. If you cast a creature spell this way, it gains haste and "At the beginning of the
/// end step, sacrifice this creature."" (CR 701.13a, 608.2g, 118.9, 611.2c): the card is cast as the ability resolves or not at
/// all. "A creature spell" is asked of the spell it was cast as, so an Adventure's instant half gains nothing (CR 716.3b). What
/// the spell gains, the permanent it becomes has too (CR 400.7a).
fn exile_until_a_spell_and_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let by = g.linked(item);
    let wanted = |q: &dyn Query, card: ObjectId| WANTED.iter().any(|&kind| q.chars(card).is(kind));
    let (_, Some(card)) = library::exile_until(g, opponent, Some(by), &wanted) else { return Ok(()) };
    g.end_sentence();
    choose::cast_up_to_free(g, item.controller, item.object, &[card], 1)?;
    g.end_sentence();
    let Some(spell) = g.obj(card).became.filter(|&spell| g.chars(spell).is(CardType::Creature)) else { return Ok(()) };
    let gained = AbilityRef::delayed(g.card_id(&CARD), SACRIFICE_THIS_CREATURE);
    instruction(g, |g| {
        g.add_effect(item.object, spell, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::Indefinite);
        g.add_effect(item.object, spell, EffectKind::AddAbility(gained), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(TAP),
        exile_until_a_spell_and_cast_it,
        "Sketch and Lore \u{2014} {2}{R}, {T}: Target opponent exiles cards from the top of their library until they exile an instant, sorcery, or creature card. You may cast that card without paying its mana cost. If you cast a creature spell this way, it gains haste and \"At the beginning of the end step, sacrifice this creature.\" Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    delayed: &[triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature.")],
    ..oracle::STRAGO_AND_RELM
};
