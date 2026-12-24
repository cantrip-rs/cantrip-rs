use cantrip_api::*;
use cantrip_mechanics::statics::all_creatures;
use cantrip_oracle as oracle;

/// "All creatures lose flying and islandwalk" (CR 702.14c, 613.1f, layer 6): whoever controls them, as the earlier layers left
/// them. The land type is read through the words of this enchantment's text (CR 612.2), and islandwalk is lost with snow
/// islandwalk (Merfolk Assassin's ruling); the other landwalks are untouched.
fn lose_flying_and_islandwalk(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let island = q.words(source).subtype(Subtype::Island);
    for lost in [Some(Keyword::Flying), Keyword::landwalk_of(island), Keyword::snow_landwalk_of(island)].into_iter().flatten() {
        chars.keywords = Keywords(chars.keywords.0 & !Keywords::of(&[lost]).0);
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, all_creatures, lose_flying_and_islandwalk, "All creatures lose flying and islandwalk.")],
    ..oracle::MYSTIC_DECREE
};
