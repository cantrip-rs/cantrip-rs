use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, lands, targets};
use cantrip_oracle as oracle;

/// "A snow Swamp" (CR 205.4g, 205.3i), Swamp read through the words of this card's text (CR 612.2).
fn snow_swamp(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).supertypes.snow && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Swamp))
}

/// "Destroy target [creature]. It can't be regenerated" (CR 701.8a, 701.19c).
fn destroy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_no_regen(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(sacrifice(1, targets::filters::creature)).and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Swamp) }>)),
            destroy_it,
            "{T}, Sacrifice a creature and a Swamp: Destroy target nonartifact creature. It can't be regenerated.",
        )
        .targets(&[targets::NONARTIFACT_CREATURE]),
        ability(
            TAP.and(sacrifice(1, targets::filters::creature)).and(sacrifice(1, snow_swamp)),
            destroy_it,
            "{T}, Sacrifice a creature and a snow Swamp: Destroy target creature. It can't be regenerated.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::VISCERID_DRONE
};
