use cantrip_api::*;
use cantrip_mechanics::most_with_the_same_name;
use cantrip_oracle as oracle;

/// "{T}: Add three mana of any one color. Activate only if you control three or more lands with the same name." (CR 605.1a,
/// 602.5b, 201.2): the condition is asked as the ability is activated, of the lands this player controls.
fn controls_three_lands_with_the_same_name(q: &dyn Query, asker: &Asker) -> bool {
    let lands: Vec<ObjectId> = q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).is(CardType::Land)).collect();
    most_with_the_same_name(q, &lands) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}: Add one mana of any color." (CR 605.1a).
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        // "{T}: Add three mana of any one color. Activate only if ..." (CR 605.1a, 602.5b).
        mana_ability(TAP, add_any_color(3), "{T}: Add three mana of any one color. Activate only if you control three or more lands with the same name.")
            .condition(controls_three_lands_with_the_same_name),
    ],
    ..oracle::SCEPTRE_OF_ETERNAL_GLORY
};
