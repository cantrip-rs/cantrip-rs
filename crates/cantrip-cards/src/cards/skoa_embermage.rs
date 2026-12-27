use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library, targets, triggers};
use cantrip_oracle as oracle;

const NAME: &str = "Skoa, Embermage";

/// "Discard another card named Skoa, Embermage" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a). This
/// permanent is on the battlefield, so any card of the hand is another.
fn card_named_skoa(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The target is chosen as the trigger goes on the stack (CR 603.3d); Skoa deals the damage (CR 120.3).
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<4>, "When Skoa enters, it deals 4 damage to any target.")
            .targets(&[targets::ANY]),
        ability(
            discard(1, card_named_skoa).and(sacrifice(2, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>)),
            effects::damage_first_target::<4>,
            "Grandeur \u{2014} Discard another card named Skoa, Embermage, Sacrifice two Mountains: Skoa deals 4 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SKOA_EMBERMAGE
};
