use cantrip_api::*;
use cantrip_mechanics::{blitz, copy, delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// Where the card's `delayed` list has the token's sacrifice, and the ability the token gains, after blitz's two.
const SACRIFICE_THE_TOKEN: u8 = 2;
const WHEN_THIS_TOKEN_DIES: u8 = 3;

fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

/// "Create a token that's a copy of another target creature you control. It gains haste and 'When this token dies, draw a card.'
/// Sacrifice it at the beginning of the next end step." (CR 707.2, 611.2a, 603.7c): the token gains both by an effect, not as part
/// of its copiable values, so a copy of it has neither; the delayed ability is about every token this made.
fn copy_a_creature_for_the_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let made = g.create_token_copies(creature, item.controller, 1)?;
    g.end_sentence();
    let draws = AbilityRef::delayed(g.card_id(&CARD), WHEN_THIS_TOKEN_DIES);
    g.one_instruction(&mut |g| {
        for &token in &made {
            g.add_effect(item.object, token, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::Indefinite);
            g.add_effect(item.object, token, EffectKind::AddAbility(draws), Duration::Indefinite);
        }
        Ok(())
    })?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, SACRIFICE_THE_TOKEN, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}").and(TAP).and(discard_cards(1)),
            copy_a_creature_for_the_turn,
            "{R}, {T}, Discard a card: Create a token that's a copy of another target creature you control. It gains haste and \"When this token dies, draw a card.\" Sacrifice it at the beginning of the next end step. Activate only as a sorcery.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ways: &[blitz::way(mana("{1}{R}"), "Blitz {1}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: &[
        blitz::DELAYED[0],
        blitz::DELAYED[1],
        copy::SACRIFICE_IT_AT_END_STEP,
        triggered(triggers::THIS_DIES, draw_a_card, "When this token dies, draw a card."),
    ],
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::JAXIS_THE_TROUBLEMAKER
};
