use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature gains your choice of vigilance, lifelink, or haste until end of turn." (CR 608.2d, 611.2a, 702.20, 702.15, 702.10):
/// the sacrifice is the cost, paid before the ability goes on the stack.
fn gain_a_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, item.object, &[Keyword::Vigilance, Keyword::Lifelink, Keyword::Haste])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::another_creature),
        gain_a_keyword,
        "Sacrifice another creature: This creature gains your choice of vigilance, lifelink, or haste until end of turn.",
    )],
    labels: &["Vigilance", "Lifelink", "Haste"],
    ..oracle::BUTCHER_OF_THE_HORDE
};
