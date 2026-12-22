use cantrip_api::*;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

/// "Have fear" (CR 702.36b), given in layer 6 (CR 613.1f).
fn have_fear(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Fear);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        have_fear,
        "Creatures you control have fear. (They can't be blocked except by artifact creatures and/or black creatures.)",
    )],
    ..oracle::INTIMIDATION
};
