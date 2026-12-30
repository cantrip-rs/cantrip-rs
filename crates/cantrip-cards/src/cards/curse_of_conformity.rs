use cantrip_api::*;
use cantrip_mechanics::{statics::{base_pt, creatures_enchanted_player_controls}, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "Nonlegendary creatures enchanted player controls have base power and toughness 3/3 and lose all creature types.";

/// "Nonlegendary creatures enchanted player controls" (CR 303.4, 613.1): the creatures `creatures_enchanted_player_controls` finds, but
/// not legendary as the earlier layers make them (CR 613.1a).
fn nonlegendary_creatures_enchanted_player_controls(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !so_far.supertypes.legendary && creatures_enchanted_player_controls(q, source, affected, so_far)
}

/// "... lose all creature types" (CR 205.3m, 613.1d, layer 4) as a static ability's `StaticDef::apply`: every creature type goes, its
/// card types and other subtypes stay.
fn lose_all_creature_types(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.iter().filter(|t| !t.is_creature_type()).fold(SubtypeSet::NONE, SubtypeSet::with);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    statics: &[
        static_ability(Layer::Type, nonlegendary_creatures_enchanted_player_controls, lose_all_creature_types, TEXT),
        static_ability(Layer::PtSet, nonlegendary_creatures_enchanted_player_controls, base_pt::<3, 3>, TEXT).continues(),
    ],
    ..oracle::CURSE_OF_CONFORMITY
};
