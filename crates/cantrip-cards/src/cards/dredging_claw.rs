use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_oracle as oracle;

/// "Whenever a creature enters from your graveyard" (CR 603.6a): a creature entering the battlefield from the graveyard of this
/// Equipment's controller, the entering creature being the trigger's subject.
fn creature_enters_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.chars(*new).is(CardType::Creature)
                && *from == Zone::graveyard(me.controller) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_enters_from_your_graveyard),
            may_attach_to_it,
            "Whenever a creature enters from your graveyard, you may attach this Equipment to it.",
        ),
        equip(mana("{1}{B}"), "Equip {1}{B}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature gets +1/+0 and has menace."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has menace.").continues(),
    ],
    ..oracle::DREDGING_CLAW
};
