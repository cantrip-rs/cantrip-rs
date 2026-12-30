use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever Beregond or another Human you control enters" (CR 603.6a, 201.5): Beregond himself, or another Human under his
/// controller's control as it enters, the subtype read through the words of his text (CR 612).
fn beregond_or_another_human_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, beregond_or_another_human_enters),
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
        "Whenever Beregond or another Human you control enters, creatures you control get +1/+1 and gain vigilance until end of turn.",
    )],
    ..oracle::BEREGOND_OF_THE_GUARD
};
