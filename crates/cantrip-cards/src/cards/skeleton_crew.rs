use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Skeleton or Pirate": a creature with either type, affected once if it has both.
fn other_creature_that_is_a_skeleton_or_pirate(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature)
        && (statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Skeleton) }>(q, source, affected, so_far)
            || statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Pirate) }>(q, source, affected, so_far))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_creature_that_is_a_skeleton_or_pirate,
        statics::plus_pt::<1, 1>,
        "Each other creature you control that's a Skeleton or Pirate gets +1/+1.",
    )],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_card_leaves_your_graveyard),
            tokens::create_a_skeleton_pirate,
            "Whenever one or more creature cards leave your graveyard, create a 2/2 black Skeleton Pirate creature token. (This ability triggers only from the battlefield.)",
        )
        .once_per_batch(),
        ability(
            cost("{5}{B}"),
            effects::return_this_card_to_battlefield_tapped,
            "{5}{B}: Return this card from your graveyard to the battlefield tapped.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SKELETON_CREW
};

pub static EXTRA: &[&CardDef] = &[&tokens::SKELETON_PIRATE];
