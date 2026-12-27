use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "{4}{G}{G}, {T}: Search your library for a card named Elvish Clancaller, put it onto the battlefield, then shuffle." (CR 701.23,
/// 701.24): the card may be left unfound (CR 701.23b), and the library is shuffled either way.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_named_to_battlefield(g, item, &CARD, false)
}

/// "Other Elves you control get +1/+1." (CR 613.4c, 205.3m)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}{G}").and(TAP),
        fetch,
        "{4}{G}{G}, {T}: Search your library for a card named Elvish Clancaller, put it onto the battlefield, then shuffle.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ cantrip_mechanics::lands::sub(Subtype::Elf) }>,
        statics::plus_pt::<1, 1>,
        "Other Elves you control get +1/+1.",
    )],
    ..oracle::ELVISH_CLANCALLER
};
