use cantrip_api::*;
use cantrip_mechanics::statics::{all_of_subtype, base_pt};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Non-Archon creatures": every creature, whoever controls it, that is no Archon as the type layer left it (CR 613.1d, 613.4b).
fn non_archon_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && !all_of_subtype::<{ lands::sub(Subtype::Archon) }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtSet,
        non_archon_creatures,
        base_pt::<3, 3>,
        "Non-Archon creatures have base power and toughness 3/3.",
    )],
    abilities: &[triggered(triggers::THIS_ENTERS, tokens::create_humans::<2>, "When this creature enters, create two 1/1 white Human creature tokens.")],
    ..oracle::HARMONIOUS_ARCHON
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
