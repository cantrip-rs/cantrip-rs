use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// The 7/7 green Giant creature token.
pub static GIANT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(7),
    toughness: Some(7),
    ..token!(Giant)
};

const SACRIFICE_TWO_FOODS: Question = Question::new(
    "SacrificeTwoFoods",
    "sacrifice two Foods?",
    "If you do, create a 7/7 green Giant creature token. Otherwise, create three Food tokens.",
    "Sacrifice two Foods",
    "Don't sacrifice",
)
.no_default();

/// "You may sacrifice two Foods. If you do, create a 7/7 green Giant creature token. Otherwise, create three Food tokens." (CR 701.21a,
/// 608.2c, 608.2d, 111.1, 111.10b): the choice to sacrifice is made as the spell resolves and not paid as a cost, so the Giant is
/// made only if two Foods really were sacrificed. With fewer than two Foods nothing is asked (CR 118.3), and the three Food tokens are
/// made, together (CR 111.1).
fn sacrifice_two_foods_for_a_giant_or_make_three_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, sacrifice(2, targets::filters::food), &SACRIFICE_TWO_FOODS)? {
        tokens::create(g, item.controller, &GIANT, 1)?;
    } else {
        tokens::create(g, item.controller, &tokens::FOOD, 3)?;
    }
    Ok(())
}

/// The Food and Giant tokens the spell makes.
pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &GIANT];

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_two_foods_for_a_giant_or_make_three_foods), ..oracle::GIANT_OPPORTUNITY };
