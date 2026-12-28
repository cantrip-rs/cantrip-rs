use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target land gains \"{T}: Add {G}{G}{G}\" until end of turn." (CR 611.2a, 613.1f, 605.1a).
fn land_gains_the_mana_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, land, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
    Ok(())
}

/// "Draw a card if you control a creature with power 3 or greater." (CR 608.2c): asked as the mode resolves, so it may be
/// chosen with no such creature (its ruling).
fn draw_with_power_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let big = g
        .permanents_of(item.controller)
        .into_iter()
        .any(|id| g.chars(id).is(CardType::Creature) && g.chars(id).power.is_some_and(|power| power >= 3));
    if big {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// "Choose one" (CR 700.2): the mode, and the second one's target, are chosen as the ability goes on the stack (CR 603.3c-d).
static MODAL: ModalDef = modes(&[
    mode(
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample]).0 }>,
        "Creatures you control get +1/+1 and gain trample until end of turn.",
    ),
    mode(land_gains_the_mana_ability, "Target land gains \"{T}: Add {G}{G}{G}\" until end of turn.").targets(&[targets::LAND]),
    mode(draw_with_power_three, "Draw a card if you control a creature with power 3 or greater."),
    mode(|g, item| effects::gain_life(g, item, 3), "You gain 3 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose one \u{2014} creatures you control get +1/+1 and gain trample until end of turn; target land gains \"{T}: Add {G}{G}{G}\" until end of turn; draw a card if you control a creature with power 3 or greater; or you gain 3 life.",
    )],
    delayed: &[mana_ability(TAP, add_n(Mana::G, 3), "{T}: Add {G}{G}{G}.")],
    ..oracle::GLORIOUS_SUNRISE
};
