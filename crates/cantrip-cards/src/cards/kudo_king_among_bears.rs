use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other creatures": every player's but Kudo itself (CR 109.2, 613.1), as the earlier layers made them.
fn other_creatures(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Creature)
}

const TEXT: &str = "Other creatures have base power and toughness 2/2 and are Bears in addition to their other types.";

/// One ability in two layers (CR 613.6): Bears in layer 4, the base power and toughness in layer 7b.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Type, other_creatures, statics::also_a::<{ lands::sub(Subtype::Bear) }>, TEXT),
        static_ability(Layer::PtSet, other_creatures, statics::base_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::KUDO_KING_AMONG_BEARS
};
