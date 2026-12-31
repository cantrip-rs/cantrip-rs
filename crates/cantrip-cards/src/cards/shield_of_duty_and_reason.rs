use cantrip_api::*;
use cantrip_mechanics::{attach, protection, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has protection from green and from blue." (CR 702.16a, 702.16g): both color words are read from this
/// Aura's own text (CR 612.2).
fn protection_from_green_and_blue(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Green as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Blue as u8 }>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        protection_from_green_and_blue,
        "Enchanted creature has protection from green and from blue.",
    )],
    ..oracle::SHIELD_OF_DUTY_AND_REASON
};
