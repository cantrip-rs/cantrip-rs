use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// Power and toughness are each the number of Wizards on the battlefield (CR 613.4a, 604.3). A face-down permanent has no
/// creature types (CR 708.2a), so it is not counted; the Nameless One itself is a Wizard once face up.
fn wizards_on_battlefield(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let wizard = q.words(source).subtype(Subtype::Wizard);
    let count = q.state().battlefield().iter().filter(|&&id| q.chars(id).has_subtype(wizard)).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

/// Morph {2}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        wizards_on_battlefield,
        "Nameless One's power and toughness are each equal to the number of Wizards on the battlefield.",
    )
    .lost_pt(0, 0)],
    ..oracle::NAMELESS_ONE
};
