use cantrip_api::*;
use cantrip_mechanics::{copy, effects, library::object_names, lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Creatures named Leitmotif Composer can't be blocked this turn." (CR 201.2a, 509.1b, 611.2c): by the name a creature has, whatever made
/// it, a token copy of it included; one that enters after the rule began is one too. Only creatures are asked (CR 205.2a).
fn creatures_named_leitmotif_composer(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && object_names(q, id).contains(&oracle::LEITMOTIF_COMPOSER.name)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature deals combat damage to a player, draw a card.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_with_mana_value_at_least::<5>),
            |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
            "Whenever you cast an instant or sorcery spell with mana value 5 or greater, create a token that's a copy of this creature.",
        ),
        ability(cost("{2}{U}"), lasting_rules::lasting_rule_this_turn, "{2}{U}: Creatures named Leitmotif Composer can't be blocked this turn."),
    ],
    lasting_rules: &[LastingRule {
        text: "Creatures named Leitmotif Composer can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: creatures_named_leitmotif_composer,
    }],
    ..oracle::LEITMOTIF_COMPOSER
};
