use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "If you don't control a Food" (CR 603.4): an intervening if, asked as the beginning of your end step triggers and again as it
/// resolves. The Food is read through the words of the source's text (CR 612.2), as Palanis Hatcher reads its Egg.
fn you_dont_control_a_food(q: &dyn Query, asker: &Asker) -> bool {
    let food = q.words(asker.source).subtype(Subtype::Food);
    !q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).has_subtype(food))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        tokens::create_a_food_token,
        "At the beginning of your end step, if you don't control a Food, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )
    .condition(you_dont_control_a_food)],
    ..oracle::BUTTERBUR_BREE_INNKEEPER
};

/// The Food token the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
