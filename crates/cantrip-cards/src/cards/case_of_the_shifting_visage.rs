use cantrip_api::*;
use cantrip_mechanics::{copy, effects, solved, triggers};
use cantrip_oracle as oracle;

/// "To solve — There are fifteen or more cards in your graveyard" (CR 720.3a): an intervening "if" (CR 603.4), asked as the end
/// step begins and again as the ability resolves; every card in the graveyard of the Case's controller counts.
fn fifteen_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.state().graveyard_cards(asker.controller).count() >= 15
}

/// "Whenever you cast a nonlegendary creature spell" (CR 603.2, 205.4a), about the spell, judged as it is on the stack.
fn you_cast_a_nonlegendary_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_spell_you_cast(q, me, event).filter(|fired| fired.subject.object().is_some_and(|spell| !q.chars(spell).supertypes.legendary))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| effects::surveil(g, item, 1), "At the beginning of your upkeep, surveil 1."),
        solved::to_solve(
            fifteen_cards_in_your_graveyard,
            "To solve \u{2014} There are fifteen or more cards in your graveyard. (If unsolved, solve at the beginning of your end step.)",
        ),
        solved::triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_nonlegendary_creature_spell),
            copy::copy_that_spell,
            "Solved \u{2014} Whenever you cast a nonlegendary creature spell, copy that spell. (The copy becomes a token.)",
        ),
    ],
    ..oracle::CASE_OF_THE_SHIFTING_VISAGE
};
