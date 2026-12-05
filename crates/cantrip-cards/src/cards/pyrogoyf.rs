use cantrip_api::*;
use cantrip_mechanics::effects::that_creature_deals_damage_equal_to_its_power_to_first_target;
use cantrip_mechanics::{goyf, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Lhurgoyf creature you control enters": one ability with two conditions, so its
/// own entry counts once. The entered permanent is the ability's subject, "that creature".
fn lhurgoyf_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) => {
            if *new == source {
                return Fired::about(Target::Object(*new));
            }
            let chars = q.chars(*new);
            if chars.is(CardType::Creature) && chars.has_subtype(q.words(source).subtype(Subtype::Lhurgoyf)) && q.controller(*new) == q.controller(source) {
                Fired::about(Target::Object(*new))
            } else {
                None
            }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, lhurgoyf_enters),
        that_creature_deals_damage_equal_to_its_power_to_first_target,
        "Whenever this creature or another Lhurgoyf creature you control enters, that creature deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    statics: &[goyf::SIZE],
    ..oracle::PYROGOYF
};
