use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, library, tokens, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealNoncreatureNonlandToHand",
    "reveal it and put it into your hand?",
    "Only a noncreature, nonland card is. It stays on top of your library if you don't",
    "Reveal it",
    "Don't",
);

/// +1: "Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it and put it into your hand."
/// (CR 701.20a): any other card, or one not taken, stays there unrevealed.
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_take(g, item, &REVEAL, |g, top| {
        let chars = g.chars(top);
        !chars.is(CardType::Creature) && !chars.is(CardType::Land)
    })?;
    Ok(())
}

/// −9: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Your opponents can't cast noncreature spells." (CR 101.2, 114.4.)
fn opponents_cast_only_creatures(q: &dyn Query, asker: &Asker, caster: PlayerId, spell: ObjectId) -> bool {
    !q.state().opponents(asker.controller).any(|p| p == caster) || q.chars(spell).is(CardType::Creature)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Narset Transcendent emblem",
    has_cost: false,
    spell_rules: &[opponents_cast_only_creatures],
    text: "Your opponents can't cast noncreature spells.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            look_at_the_top_card,
            "+1: Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it and put it into your hand.",
        ),
        ability(
            loyalty(-2),
            delayed::watch_for_the_next::<0>,
            "\u{2212}2: When you next cast an instant or sorcery spell from your hand this turn, it gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)",
        ),
        ability(loyalty(-9), emblem, "\u{2212}9: You get an emblem with \"Your opponents can't cast noncreature spells.\""),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
        effects::the_cast_spell_gains_rebound,
        "When you next cast an instant or sorcery spell from your hand this turn, it gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)",
    )],
    ..oracle::NARSET_TRANSCENDENT
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
