use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ATTACKS_OR_BLOCKS;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS_OR_BLOCKS,
            tokens::create_a_food_token,
            "Whenever this creature attacks or blocks, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        // "Sacrifice two Foods" (CR 701.21a, 205.3g): any two Food artifacts, tokens or not, paid as a cost.
        ability(sacrifice(2, filters::food), |g, item| effects::draw(g, item, 1), "Sacrifice two Foods: Draw a card."),
    ],
    ..oracle::SAVVY_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
