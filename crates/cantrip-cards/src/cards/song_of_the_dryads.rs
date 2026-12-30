use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands::sub, statics, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "Enchanted permanent is a colorless Forest land.";

/// "Enchanted permanent is a ... Forest land" (CR 205.1a, 613.1d, layer 4): land becomes its only card type, and the subtypes of the
/// types it lost go with them; Forest becomes its only land type, so it loses the abilities of its rules text and has
/// "{T}: Add {G}" (CR 305.6, 305.7). Its name and supertypes stay (the ruling).
fn a_forest_land(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Land]);
    statics::set_land_type::<{ sub(Subtype::Forest) }>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    statics: &[
        sets_land_subtypes(attached_object, a_forest_land, TEXT),
        static_ability(Layer::Color, attached_object, statics::colorless, TEXT).continues(),
    ],
    ..oracle::SONG_OF_THE_DRYADS
};
