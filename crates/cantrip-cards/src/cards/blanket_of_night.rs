use cantrip_api::*;
use cantrip_oracle as oracle;

fn affects(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land)
}

fn apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(view.words(source).subtype(Subtype::Swamp));
}

/// Each land is a Swamp in addition to its other land types (CR 305.7, 613.1d).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Type, affects, apply, "Each land is a Swamp in addition to its other land types.")],
    ..oracle::BLANKET_OF_NIGHT
};
