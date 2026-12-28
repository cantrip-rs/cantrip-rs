use cantrip_api::*;
use cantrip_mechanics::{replacements, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead." (CR
/// 614.1a, 611.2a): an effect of the player who activated it, on any source they control as the damage would be dealt, and one that
/// goes on without this creature. Each activation doubles once more (CR 614.5).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            |g, item| tokens::create_one_for_each_opponent(g, item, &tokens::GOBLIN),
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
        |q, asker, _, proposal| replacements::damage_you_deal_to_an_opponent(q, asker, proposal),
        replacements::it_deals_double_that_damage,
        "deals double that damage instead",
    )
    .text("If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead.")],
    ..oracle::GOBLIN_GOLIATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
