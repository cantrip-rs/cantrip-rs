use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_mechanics::library::{ask_may_search, search_to_hand, Find};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a creature card with mana value 1 or less?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

/// "You may search your library for a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle"
/// (CR 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ask_may_search(g, item.controller, item.object, &ASK)? {
        return Ok(());
    }
    search_to_hand(g, item.controller, item.object, Find::ONE.revealed(), |q, c| q.chars(c).is(CardType::Creature) && q.mana_value(c) <= 1)?;
    Ok(())
}

/// "Your opponents can't cast noncreature spells this turn" (CR 101.2, 611.2a): one rule about each of them.
fn opponents_cant_cast_noncreature_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            search,
            "When this creature enters, you may search your library for a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            SACRIFICE_THIS,
            opponents_cant_cast_noncreature_spells,
            "Sacrifice this creature: Your opponents can't cast noncreature spells this turn.",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "Your opponents can't cast noncreature spells this turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::noncreature_spells,
    }],
    ..oracle::RANGER_CAPTAIN_OF_EOS
};
