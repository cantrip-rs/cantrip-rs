use cantrip_api::*;
use cantrip_mechanics::{replacements, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create a number of 1/1 red Goblin creature tokens equal to the number of opponents you have" (CR 111.1, 608.2h): counted as this
/// resolves.
fn a_goblin_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::GOBLIN, opponents)?;
    Ok(())
}

/// "If a source you control would deal damage to an opponent" (CR 120.3): to the player, not to a permanent of theirs.
fn your_sources_damage_to_an_opponent(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if matches!(d.target, Target::Player(_)))
        && replacements::damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
}

/// "If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead." (CR
/// 614.1a, 611.2a): an effect of the player who activated it, on any source they control as the damage would be dealt, and one that
/// goes on without this creature. Each activation doubles once more (CR 614.5).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            a_goblin_for_each_opponent,
            "When this creature enters, create a number of 1/1 red Goblin creature tokens equal to the number of opponents you have.",
        ),
        ability(
            cost("{3}{R}").and(TAP),
            replacements::make_replacement_this_turn,
            "{3}{R}, {T}: If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        your_sources_damage_to_an_opponent,
        replacements::it_deals_double_that_damage,
        "deals double that damage instead",
    )
    .text("If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead.")],
    ..oracle::GOBLIN_GOLIATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
