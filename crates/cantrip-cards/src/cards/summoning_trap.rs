use cantrip_api::*;
use cantrip_mechanics::{history, library, select};
use cantrip_oracle as oracle;

/// "If a creature spell you cast this turn was countered by a spell or ability an opponent controlled" (CR 118.9, 701.6a): a spell
/// that was a creature spell as you cast it, and that an opponent's spell or ability countered; one that did not resolve because
/// its targets were illegal, or that you countered yourself, does not count.
fn an_opponent_countered_your_creature_spell(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).filter(|cast| cast.is(CardType::Creature)).any(|cast| {
        q.history().select(EventQuery::kind(EventMask::COUNTERED).object(cast.spell).this_turn()).any(|r| {
            history::by_a_spell_or_ability_an_opponent_controlled(q, r.cause, asker.controller)
        })
    })
}

/// "Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. Put the rest on
/// the bottom of your library in any order." (CR 608.2c): all of a library of seven or fewer, and nobody but you sees the cards
/// left.
fn look_at_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 7, select::CREATURE_CARD, false, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_seven),
    ways: &[way(cost("{0}"), ZoneKind::Hand, "Pay {0}").condition(an_opponent_countered_your_creature_spell)],
    ..oracle::SUMMONING_TRAP
};
