use cantrip_api::*;
use cantrip_mechanics::{effects, next_creature_counter, replacements, targets};
use cantrip_oracle as oracle;

/// "Each creature you control enters" (CR 614.1c, 614.12): a permanent about to enter the battlefield under the effect's
/// controller that would be a creature there.
fn a_creature_enters_under_you(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && q.chars(z.object).is(CardType::Creature))
}

/// "This turn, each creature you control enters with an additional +1/+1 counter on it." (CR 611.2a, 614.1c): each resolution makes
/// one more such effect, and each applies once to a creature entering (CR 614.5). "{G}{U}, Remove a +1/+1 counter from a creature
/// you control: Draw a card." (CR 602.1a, 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{G}{U}"),
            replacements::make_replacement_this_turn,
            "{G}{U}: This turn, each creature you control enters with an additional +1/+1 counter on it.",
        ),
        ability(
            cost("{G}{U}").and(remove_kind_counters_among(CounterKind::PlusOne, 1, targets::filters::creature)),
            |g, item| effects::draw(g, item, 1),
            "{G}{U}, Remove a +1/+1 counter from a creature you control: Draw a card.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        a_creature_enters_under_you,
        next_creature_counter::add_a_counter,
        "enters with an additional +1/+1 counter",
    )
    .text("This turn, each creature you control enters with an additional +1/+1 counter on it.")],
    ..oracle::ZAMECK_GUILDMAGE
};
