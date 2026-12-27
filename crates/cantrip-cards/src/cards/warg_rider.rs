use cantrip_api::*;
use cantrip_mechanics::statics::{have_menace, other_of_subtype_you_control};
use cantrip_mechanics::{amass, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Other Orcs and Goblins you control have menace." (CR 702.111, 205.3m): the other permanents its controller controls that
/// are Orcs or Goblins.
fn other_orcs_and_goblins_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_of_subtype_you_control::<{ lands::sub(Subtype::Orc) }>(q, source, affected, so_far)
        || other_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_orcs_and_goblins_you_control, have_menace, "Other Orcs and Goblins you control have menace.")],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        amass::amass_orcs::<2>,
        "At the beginning of combat on your turn, amass Orcs 2.",
    )],
    ..oracle::WARG_RIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
