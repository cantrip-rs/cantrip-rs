use cantrip_api::*;
use cantrip_mechanics::{attach, protection, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has protection from black and from red." (CR 702.16a, 702.16g): both color words are read from this Aura's
/// own text (CR 612.2).
fn protection_from_black_and_red(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Black as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        protection_from_black_and_red,
        "Enchanted creature has protection from black and from red.",
    )],
    ..oracle::MASK_OF_LAW_AND_GRACE
};
