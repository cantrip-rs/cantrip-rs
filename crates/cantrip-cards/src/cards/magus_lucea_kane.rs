use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost or activate an ability with {X} in its activation cost this
/// turn, copy that spell or ability." (CR 605.3, 603.7b): a mana ability, so nothing responds to it; adding the mana and setting up
/// the card's delayed ability number 0 are one resolution. The delayed ability triggers once, on whichever comes first, whether or
/// not that mana was spent on it, and ends with the turn if neither comes.
fn add_two_and_copy_the_next_with_x(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 2);
    let this = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::NextThisTurn, asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::plus_one_counter_on_target,
            "Spiritual Leader \u{2014} At the beginning of combat on your turn, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        mana_ability(
            TAP,
            add_n(Mana::C, 2).by(add_two_and_copy_the_next_with_x),
            "Psychic Stimulus \u{2014} {T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost or activate an ability with {X} in its activation cost this turn, copy that spell or ability. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), triggers::you_cast_or_activate_with_x_in_the_cost),
        copy::copy_that_spell_or_ability,
        "When you next cast a spell with {X} in its mana cost or activate an ability with {X} in its activation cost this turn, copy that spell or ability. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::MAGUS_LUCEA_KANE
};
