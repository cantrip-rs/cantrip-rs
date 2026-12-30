use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as this creature is enchanted by [so many] Auras" (CR 303.4b, 604.1): at least `MIN` of them, anyone's, and at most `MAX`.
fn itself_enchanted_by<const MIN: usize, const MAX: usize>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if source != affected {
        return false;
    }
    let state = view.state();
    let auras = state.battlefield().iter().filter(|&&id| state.obj(id).attached_to == Some(source) && view.chars(id).has_subtype(Subtype::Aura)).count();
    (MIN..=MAX).contains(&auras)
}

const TWO: &str = "As long as this creature is enchanted by exactly two Auras, it has base power and toughness 5/5 and vigilance.";
const THREE: &str = "As long as this creature is enchanted by three or more Auras, it has base power and toughness 10/10, vigilance, and trample.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtSet,
            itself_enchanted_by::<1, 1>,
            statics::base_pt::<3, 3>,
            "As long as this creature is enchanted by exactly one Aura, it has base power and toughness 3/3.",
        ),
        static_ability(Layer::Ability, itself_enchanted_by::<2, 2>, statics::have_vigilance, TWO),
        static_ability(Layer::PtSet, itself_enchanted_by::<2, 2>, statics::base_pt::<5, 5>, TWO).continues(),
        static_ability(Layer::Ability, itself_enchanted_by::<3, { usize::MAX }>, statics::have_vigilance_and_trample, THREE),
        static_ability(Layer::PtSet, itself_enchanted_by::<3, { usize::MAX }>, statics::base_pt::<10, 10>, THREE).continues(),
    ],
    ..oracle::TIMBER_PALADIN
};
