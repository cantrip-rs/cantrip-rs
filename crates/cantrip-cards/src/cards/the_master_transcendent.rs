use cantrip_api::*;
use cantrip_mechanics::{history, targets, triggers};
use cantrip_oracle as oracle;

/// "When The Master enters, target player gets two rad counters." (CR 122.1)
fn irradiate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.give_rad(player, 2);
    }
    Ok(())
}

/// "Target creature card in a graveyard that was milled this turn" (CR 115.1, 701.17a, 400.7): in any player's graveyard, still the
/// object a mill this turn put there. A card put there from a library without the word "mill" is none (the ruling).
fn creature_card_milled_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_CARD_IN_A_GRAVEYARD.filter)(q, asker, t)
        && matches!(t, Target::Object(card) if history::put_into_graveyard_this_turn(q, card).is_some_and(|(_, reason)| reason == ZoneReason::Mill))
}

/// "It's a green Mutant with base power and toughness 3/3. (It loses its other colors and creature types.)" (CR 105.3, 205.1a, 613.4b):
/// what it enters as (CR 611.2e, 614.12), its other card types and subtypes kept, over whatever defines its power and toughness.
static AS_A_GREEN_MUTANT: EntersAs = EntersAs {
    loses_subtypes_of: &[CardType::Creature],
    subtypes: &[Subtype::Mutant],
    colors: Some(ColorSet::of(Color::Green)),
    power_toughness: Some((3, 3)),
    ..EntersAs::NONE
};

fn put_it_onto_the_battlefield_as_a_mutant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_as(card, item.controller, item, &AS_A_GREEN_MUTANT)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, irradiate, "When The Master enters, target player gets two rad counters.").targets(&[targets::PLAYER]),
        ability(
            TAP,
            put_it_onto_the_battlefield_as_a_mutant,
            "{T}: Put target creature card in a graveyard that was milled this turn onto the battlefield under your control. It's a green Mutant with base power and toughness 3/3. (It loses its other colors and creature types.)",
        )
        .targets(&[target(creature_card_milled_this_turn)]),
    ],
    ..oracle::THE_MASTER_TRANSCENDENT
};
