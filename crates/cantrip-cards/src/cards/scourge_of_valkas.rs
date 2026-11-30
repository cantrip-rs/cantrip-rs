use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Dragon you control enters" (CR 603.6a): the shared trigger - this creature whatever it is
/// as it enters, or another Dragon under your control as it entered, Dragon read through this card's words (CR 612) - about the
/// permanent that entered (`StackItem::subject`), which is "it", the source of the damage.
fn this_or_another_dragon_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, .. } = event else { return None };
    triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Dragon) }>(q, me, event).and(Fired::about(Target::Object(*new)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_dragon_enters),
            effects::subject_deals_damage_equal_to_dragons_you_control_to_target,
            "Whenever this creature or another Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.",
        )
        .targets(&[targets::ANY.labelled("Any target for the Dragon to deal damage to")]),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::SCOURGE_OF_VALKAS
};
