use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "This land is every nonbasic land type." (CR 604.3, 205.3i): a characteristic-defining ability, so it works in every zone and
/// applies first in layer 4 (CR 613.3), before an effect that sets the land's types (Blood Moon, CR 305.7). Every land type but
/// the five basic ones (CR 305.8), Planet and Town too, as the Comprehensive Rules list them (the ruling of 2024-06-07).
fn every_nonbasic_land_type(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.union(SubtypeSet::LAND_TYPES.minus(SubtypeSet::of(&lands::BASIC_LAND_TYPES)));
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::Type, every_nonbasic_land_type, "This land is every nonbasic land type.")],
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}."), lands::ANY_COLOR_FOR_ONE],
    ..oracle::PLANAR_NEXUS
};
