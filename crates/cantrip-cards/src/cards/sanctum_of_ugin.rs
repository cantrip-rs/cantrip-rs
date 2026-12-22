use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast a colorless spell with mana value 7 or greater" (CR 603.2, 105.2c, 202.3): the spell as it is on the stack,
/// with no color and a mana value of 7 or more. Both tests are the existing ones: the spell is one the player cast, and each is
/// read from the spell itself.
fn colorless_spell_of_mana_value_7_or_more(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_with_mana_value_at_least::<7>(q, me, event)?;
    triggers::colorless_spell_you_cast(q, me, event)
}

const SACRIFICE: Question = Question::new(
    "SacrificeSanctum",
    "sacrifice this land?",
    "Search your library for a colorless creature card, reveal it, put it into your hand, then shuffle",
    "Sacrifice",
    "Don't sacrifice",
);

/// "A colorless ... card" (CR 105.2c): a card with no color, as it is in the library (Conduit of Ruin's rule).
fn colorless(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.is_empty())
}

const COLORLESS_CREATURE: Selection =
    Selection::of(up_to(1), &[select::part(&(colorless as SelectFn), 0, ""), select::CREATURE]).called("colorless creature");

/// "You may sacrifice this land. If you do, search your library for a colorless creature card, reveal it, put it into your hand,
/// then shuffle" (CR 701.21a, 701.23, 701.20): the sacrifice is a choice, asked only if the land can be sacrificed, and the search
/// follows only if it was made.
fn sacrifice_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.can_sacrifice(you, item.object)
        || !effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))?
        || g.sacrifice(you, &[item.object]).is_empty()
    {
        return Ok(());
    }
    g.end_sentence();
    find_to_hand(g, you, item.object, COLORLESS_CREATURE, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        triggered(
            when_asked(EventMask::SPELL_CAST, colorless_spell_of_mana_value_7_or_more),
            sacrifice_and_search,
            "Whenever you cast a colorless spell with mana value 7 or greater, you may sacrifice this land. If you do, search your library for a colorless creature card, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::SANCTUM_OF_UGIN
};
