use cantrip_api::*;
use cantrip_mechanics::{hand, statics};
use cantrip_oracle as oracle;

/// "You may put a blue or red creature card from your hand onto the battlefield" (CR 608.2d): either color is enough, and both are
/// read through the words of this ability's text (CR 612.2).
fn put_blue_or_red_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (blue, red) = (words.color(Color::Blue), words.color(Color::Red));
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| {
        c.is(CardType::Creature) && (c.colors.has(blue) || c.colors.has(red))
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other blue creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Red as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other red creatures you control get +1/+1.",
        ),
    ],
    abilities: &[ability(
        cost("{U/R}{U/R}{U/R}{U/R}"),
        put_blue_or_red_creature,
        "{U/R}{U/R}{U/R}{U/R}: You may put a blue or red creature card from your hand onto the battlefield.",
    )],
    ..oracle::MINDWRACK_LIEGE
};
