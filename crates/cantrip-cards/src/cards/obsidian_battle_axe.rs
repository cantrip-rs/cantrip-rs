use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_oracle as oracle;

/// "Whenever a Warrior creature enters" (CR 603.6a): a Warrior creature under any player's control, as it entered; the trigger is about it.
/// The Equipment's controller decides whether to attach (`attach::may_attach_to_it`).
fn warrior_creature_enters(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.chars(*new).is(CardType::Creature)
                && q.chars(*new).has_subtype(q.words(asker.source).subtype(Subtype::Warrior)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, warrior_creature_enters),
            attach::may_attach_to_it,
            "Whenever a Warrior creature enters, you may attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_haste, "Equipped creature gets +2/+1 and has haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1 and has haste.").continues(),
    ],
    ..oracle::OBSIDIAN_BATTLE_AXE
};
