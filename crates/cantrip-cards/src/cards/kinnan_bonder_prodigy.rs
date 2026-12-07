use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{library, mana, select};
use cantrip_oracle as oracle;

/// "Whenever you tap a nonland permanent for mana" (CR 106.12, 106.12a, 605.1b): a permanent that is not a land as it is
/// tapped, tapped by this ability's controller (whoever controls the permanent), handed to `mana::that_land_produced` for the
/// types of mana its ability produced - nothing produced triggers nothing. A land creature is a land: it does not trigger.
fn you_tap_a_nonland_permanent_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::TappedForMana { permanent, player, produced } if player == q.controller(source) && !q.chars(permanent).is(CardType::Land) => {
            mana::that_land_produced(permanent, player, produced)
        }
        _ => None,
    }
}

/// "A non-Human creature card" (CR 205.2a, 205.3m): a creature card without the subtype Human, "Human" read through the words
/// of the text of the object asking (CR 612).
fn non_human_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let human = q.words(choice.source).subtype(Subtype::Human);
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) && !q.chars(card).has_subtype(human))
}

const NON_HUMAN_CREATURE_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::part(&(non_human_creature as SelectFn), 0, "")]).called("non-Human creature");

/// "Look at the top five cards of your library. You may put a non-Human creature card from among them onto the battlefield.
/// Put the rest on the bottom of your library in a random order." (CR 608.2c, 401.4): a smaller library shows what it has
/// (CR 609.3); choosing none is declining.
fn look_for_a_non_human_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 5, NON_HUMAN_CREATURE_CARD, false, library::Rest::BottomRandom)?;
    Ok(())
}

/// "Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced." A triggered mana
/// ability (CR 605.1b): no target, triggered by a mana ability, it could add mana - so it resolves at once (CR 605.4a). One
/// type of those the permanent produced, chosen when there were two or more, with none of its restrictions or riders (rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::TAPPED, you_tap_a_nonland_permanent_for_mana),
            mana::add_one_mana_of_any_type_that_land_produced,
            "Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced.",
        )
        .mana_ability(TriggeredMana::OneOfProduced),
        ability(
            cost("{5}{G}{U}"),
            look_for_a_non_human_creature,
            "{5}{G}{U}: Look at the top five cards of your library. You may put a non-Human creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::KINNAN_BONDER_PRODIGY
};
