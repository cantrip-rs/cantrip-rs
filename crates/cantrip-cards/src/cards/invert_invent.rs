use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Switch the power and toughness of each of up to two target creatures until end of turn." (CR 613.4d, 611.2a): each
/// creature still a legal target as it resolves is switched, fixed to it as the spell resolves; a target that has become
/// illegal is skipped and the others are still switched (CR 608.2b).
fn invert_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The one sentence switches every chosen creature: one instruction (`Game::one_instruction`), so the state triggers judge it whole.
    g.one_instruction(&mut |g| {
        for creature in targets::legal_objects(g, item) {
            effects::switch_power_toughness_this_turn(g, item.object, creature);
        }
        Ok(())
    })
}

/// "Instant card" and "sorcery card" (CR 205.2a): the cards chosen are none, one that is either kind, or one of each.
fn instant_and_sorcery(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_of_each(choice, |card| q.chars(card).is(CardType::Instant), |card| q.chars(card).is(CardType::Sorcery))
}

/// "Search your library for an instant card and/or a sorcery card, reveal them, put them into your hand, then shuffle."
/// (CR 701.23, 701.23b): at most one instant and at most one sorcery are found, and either may be left unfound, so the
/// search may find nothing; the library is shuffled either way.
fn invent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(2))
        .with(select::part(&(instant_and_sorcery as SelectFn), 0, "one an instant, one a sorcery"))
        .called("instant and sorcery");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// Invert: the switch of `invert_each_target`, on up to two creatures (CR 115.1, 601.2c). Cast for {U/R} (hybrid: blue or red pays).
pub static INVERT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], invert_each_target),
    ..oracle::INVERT
};

/// Invent: the search of `invent`, cast for {4}{U}{R}.
pub static INVENT: CardDef = CardDef {
    spell: spell(&[], invent),
    ..oracle::INVENT
};

pub static CARD: CardDef = CardDef { split: Some((&INVERT, &INVENT)), ..oracle::INVERT_INVENT };

pub static EXTRA: &[&CardDef] = &[&INVERT, &INVENT];
