use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst};
use cantrip_oracle as oracle;

/// "Remove a +1/+1 counter from this creature: This creature gains your choice of flying, first strike, or haste until end of turn." (CR 702.9, 702.7, 702.10, 611.2a).
fn gain_a_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, item.object, &[Keyword::Flying, Keyword::FirstStrike, Keyword::Haste])
}

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 1),
        gain_a_keyword,
        "Remove a +1/+1 counter from this creature: This creature gains your choice of flying, first strike, or haste until end of turn.",
    )],
    labels: &["flying", "first strike", "haste"],
    ..oracle::LUNAR_AVENGER
};
