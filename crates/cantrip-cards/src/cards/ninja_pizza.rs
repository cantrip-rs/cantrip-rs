use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your second main phase, create a Food token." (CR 505.1, 603.2): the trigger is the start of this
/// controller's second main phase, and the Food is made once for each time it happens (CR 111.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_SECOND_MAIN_PHASE,
        tokens::create_a_food_token,
        "At the beginning of your second main phase, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    // "{T}, Sacrifice this artifact: Add one mana of any color.", the mana ability the Foods are given: the Food is its source
    // and is sacrificed as a cost (CR 113.7, 111.10b).
    delayed: &[mana_ability(TAP.and(SACRIFICE_THIS), add_any_color(1), "{T}, Sacrifice this artifact: Add one mana of any color.")],
    // "Foods you control have ..." (CR 613.1f, layer 6): the Foods are artifacts with the Food subtype, tokens or not, each one's own
    // Food ability kept (CR 111.10b).
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Food) }>,
        statics::grant_delayed_ability,
        "Foods you control have \"{T}, Sacrifice this artifact: Add one mana of any color.\"",
    )],
    ..oracle::NINJA_PIZZA
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
