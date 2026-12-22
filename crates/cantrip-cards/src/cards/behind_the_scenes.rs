use cantrip_api::*;
use cantrip_mechanics::{effects, statics::your_creatures};
use cantrip_oracle as oracle;

/// "Have skulk" (CR 702.118b), given in layer 6 (CR 613.1f).
fn have_skulk(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Skulk);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        have_skulk,
        "Creatures you control have skulk. (They can't be blocked by creatures with greater power.)",
    )],
    abilities: &[ability(
        cost("{4}{W}"),
        effects::creatures_you_control_get::<1, 1>,
        "{4}{W}: Creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::BEHIND_THE_SCENES
};
