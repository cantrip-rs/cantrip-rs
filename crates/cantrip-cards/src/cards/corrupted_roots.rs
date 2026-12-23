use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Enchant Forest or Plains" (CR 702.5a, 303.4a): a permanent that is a Forest or a Plains now, the words read as this Aura's
/// text has them (CR 612.2). An Aura on a permanent that stops being one is put into its owner's graveyard (CR 704.5m).
fn forest_or_plains(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Forest, Subtype::Plains])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(forest_or_plains)),
    abilities: &[triggered(
        ATTACHED_PERMANENT_BECOMES_TAPPED,
        effects::lose_life_subject_controller::<2>,
        "Whenever enchanted land becomes tapped, its controller loses 2 life.",
    )],
    ..oracle::CORRUPTED_ROOTS
};
