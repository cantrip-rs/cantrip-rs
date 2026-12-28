use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control a creature with power 7 or greater" (CR 603.4: asked as it would trigger and again as it resolves).
fn you_control_a_creature_with_power_7_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let c = q.chars(id);
        c.is(CardType::Creature) && c.power.is_some_and(|p| p >= 7)
    })
}

/// Reach (CR 702.17, the content's keyword), "At the beginning of your upkeep, if you control a creature with power 7 or
/// greater, draw a card." and "{T}: Add one mana of any color." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| effects::draw(g, item, 1),
            "At the beginning of your upkeep, if you control a creature with power 7 or greater, draw a card.",
        )
        .condition(you_control_a_creature_with_power_7_or_greater),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::BUGENHAGEN_WISE_ELDER
};
